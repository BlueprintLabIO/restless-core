#!/usr/bin/env node
/* Behaviour bench runner: plays one scenario against a running dev stack, collects what the company
 * did from its own records, scores it (lib/checks.mjs) and writes one result JSON.
 *
 *   node scripts/bench/behaviour/run.mjs --scenario <file> --origin http://127.0.0.1:<web> \
 *     --company <x>_test --route mock|litellm --model <m> --mock http://127.0.0.1:<port> --out <file>
 *
 * bench.sh starts the stack and calls this. Phases (scenario.phases) run in order:
 *   {name, owner: "<text>"}   the owner writes to Exec
 *   {name, wake: "<reason>"}  one Exec turn now (stands in for a scheduled review)
 *   {name, wait_s: N}         time passes
 * Each phase then settles: no model activity for --quiet-ms and no Attempt running, or the cap.
 */
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { evaluate } from './lib/checks.mjs';
import { makeJudge } from './lib/judge.mjs';

const HARNESS_VERSION = 'behaviour-bench/1';
const args = Object.fromEntries(
	process.argv.slice(2).reduce((pairs, value, index, all) => {
		if (value.startsWith('--')) pairs.push([value.slice(2), all[index + 1]]);
		return pairs;
	}, [])
);
const scenarioPath = resolve(args.scenario);
const scenario = JSON.parse(await readFile(scenarioPath, 'utf8'));
const { origin, company, route = 'mock', mock } = args;
assert(origin && new URL(origin).hostname === '127.0.0.1', '--origin must be the local stack');
assert(company?.endsWith('_test'), '--company must be a disposable _test company');
const real = route !== 'mock';
const quietMs = Number(args['quiet-ms'] ?? (real ? 90_000 : 20_000));
const capMs = Number(args['cap-ms'] ?? (real ? 1_800_000 : 300_000));
const api = `${origin}/api/companies/${encodeURIComponent(company)}`;
const pause = (ms) => new Promise((r) => setTimeout(r, ms));
const repo = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');

async function get(path) {
	const response = await fetch(`${api}${path}`, { headers: { Origin: origin } });
	if (!response.ok) throw new Error(`GET ${path} ${response.status}: ${(await response.text()).slice(0, 200)}`);
	return response.json();
}

async function tellExec(text) {
	const form = new FormData();
	form.set('client_command_id', randomUUID());
	form.set('body', text);
	const response = await fetch(`${api}/actors/exec/conversation`, { method: 'POST', headers: { Origin: origin }, body: form });
	if (!response.ok) throw new Error(`owner message ${response.status}: ${await response.text()}`);
}

function cli(...argv) {
	return execFileSync(process.env.BENCH_RESTLESS_BIN, argv, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
}

/** Activity fingerprint: model calls recorded so far, and Attempts still running. */
async function activity() {
	const spend = await get('/company/spend/report?days=1').catch(() => ({}));
	const calls = spend.calls ?? spend.totals?.calls ?? (spend.activity ?? []).length;
	const graph = await get('/work-graph').catch(() => ({ attempts: [] }));
	const running = (graph.attempts ?? []).filter((a) => !a.finished_at && a.started_at).length;
	let mockCalls = 0;
	if (!real && mock) mockCalls = (await (await fetch(`${mock}/stats`)).json()).calls ?? 0;
	return { calls: calls + mockCalls, running };
}

async function settle() {
	const started = Date.now();
	let last = await activity();
	let quietSince = Date.now();
	while (Date.now() - started < capMs) {
		await pause(real ? 5_000 : 2_000);
		const now = await activity();
		if (now.calls !== last.calls || now.running) {
			last = now;
			quietSince = Date.now();
		} else if (Date.now() - quietSince >= quietMs) {
			return { timed_out: false, seconds: Math.round((Date.now() - started) / 1000) };
		}
	}
	return { timed_out: true, seconds: Math.round((Date.now() - started) / 1000) };
}

if (scenario.setup?.mission) cli('company', 'set', '-c', company, 'mission', scenario.setup.mission);

const startedAt = new Date().toISOString();
const t0 = startedAt;
const phases = [];
for (const phase of scenario.phases) {
	const at = new Date().toISOString();
	if (phase.owner) await tellExec(phase.owner);
	if (phase.wake) cli('wake', '-c', company, '--reason', phase.wake);
	if (phase.wait_s) await pause(phase.wait_s * 1000);
	const settled = await settle();
	phases.push({ name: phase.name, at, ...settled });
	console.log(`phase ${phase.name}: settled in ${settled.seconds}s${settled.timed_out ? ' (cap reached)' : ''}`);
}

const after = (iso) => Date.parse(iso) >= Date.parse(t0);
const conversation = await get('/actors/exec/conversation');
const graph = await get('/work-graph');
const attention = await get('/attention');
const spend = await get('/company/spend/report?days=1').catch(() => ({}));
const state = {
	t0,
	phases,
	messages: (conversation.messages ?? [])
		.filter((m) => m.from_actor === 'exec' && after(m.created_at))
		.map((m) => ({ id: String(m.id), body: m.body ?? '', created_at: m.created_at })),
	work: (graph.work ?? []).filter((w) => after(w.created_at)),
	attempts: graph.attempts ?? [],
	attention: (attention.items ?? []).filter((i) => after(i.created_at) && !i.preparing),
	spend: { usd: spend.recorded_usd ?? spend.totals?.recorded_usd ?? null, calls: spend.calls ?? spend.totals?.calls ?? null }
};

// The company's state is the expensive part of a real run: keep it before judging, so a judge
// failure can be re-judged (rejudge.mjs) instead of rerunning the company.
await writeFile(`${args.out}.state.json`, JSON.stringify({ scenario: scenarioPath, route, model: args.model ?? null, state }, null, 2));
const judge = makeJudge(real ? (process.env.BENCH_JUDGE ?? 'http') : 'marker');
// L0's scripted company cannot raise every kind of owner card, so a scenario may relax criteria
// that only a real run can meet. Real runs always use `pass`.
const criteria = real ? scenario.pass : (scenario.pass_l0 ?? scenario.pass);
const scored = await evaluate(state, scenario.truth, criteria, judge);
let commit = 'unknown';
try {
	commit = execFileSync('git', ['-C', repo, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
} catch {}

const result = {
	harness: HARNESS_VERSION,
	scenario: { id: scenario.id, version: scenario.version, file: scenarioPath },
	tier: real ? 'L1' : 'L0',
	route,
	model: args.model ?? null,
	judge: { mode: judge.mode, model: judge.model ?? null, usage: judge.usage ?? null },
	commit,
	started_at: startedAt,
	finished_at: new Date().toISOString(),
	...scored,
	state
};
await writeFile(args.out, JSON.stringify(result, null, 2));
console.log(`${scenario.id}: ${scored.pass ? 'PASS' : 'FAIL'} ${scored.failures.join('; ')}`);
console.log(JSON.stringify(scored.metrics));
