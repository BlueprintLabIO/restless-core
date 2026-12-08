#!/usr/bin/env node
/* Re-judge a saved run without rerunning the company: after a judge failure, a judge change, or to
 * compare judges on the same states (calibration).
 *
 *   node rejudge.mjs --state <out>.state.json --out <result.json> [--judge claude|omp|http]
 */
import { execFileSync } from 'node:child_process';
import { readFile, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { evaluate } from './lib/checks.mjs';
import { makeJudge } from './lib/judge.mjs';

const args = Object.fromEntries(
	process.argv.slice(2).reduce((p, v, i, a) => (v.startsWith('--') && p.push([v.slice(2), a[i + 1]]), p), [])
);
const saved = JSON.parse(await readFile(args.state, 'utf8'));
const scenario = JSON.parse(await readFile(saved.scenario, 'utf8'));
const real = saved.route !== 'mock';
const judge = makeJudge(args.judge ?? (real ? 'claude' : 'marker'));
const scored = await evaluate(saved.state, scenario.truth, real ? scenario.pass : (scenario.pass_l0 ?? scenario.pass), judge);
let commit = 'unknown';
try {
	commit = execFileSync('git', ['-C', resolve(dirname(fileURLToPath(import.meta.url)), '../../..'), 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
} catch {}
const result = {
	harness: 'behaviour-bench/1',
	scenario: { id: scenario.id, version: scenario.version, file: saved.scenario },
	tier: real ? 'L1' : 'L0',
	route: saved.route,
	model: saved.model,
	judge: { mode: judge.mode, model: judge.model ?? null, usage: judge.usage ?? null },
	commit,
	rejudged_at: new Date().toISOString(),
	...scored,
	state: saved.state
};
await writeFile(args.out, JSON.stringify(result, null, 2));
console.log(`${scenario.id}: ${scored.pass ? 'PASS' : 'FAIL'} ${scored.failures.join('; ')}`);
console.log(JSON.stringify(scored.metrics));
