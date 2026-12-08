#!/usr/bin/env node
/* Aggregate behaviour-bench results: per scenario, each metric's mean and range over k runs, pass^k
 * (every run passed) and pass rate. Optionally:
 *   --noise <noise.json>      bands from A/A runs; a change counts only beyond its band
 *   --baseline <report.json>  an earlier report (another commit) to compare against
 *   --expect <expect.json>    {"S2.doable_recall": "up", ...}: moves the PR declared; others are flagged
 *   --write-noise <file>      treat these results as A/A runs of one commit and write their bands
 *   --history <file>          append one line per scenario with every confounder
 *
 *   node scripts/bench/behaviour/report.mjs <results dir> [--out report.json] [options]
 */
import { appendFile, readdir, readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const [dir, ...rest] = process.argv.slice(2);
const opt = Object.fromEntries(rest.reduce((p, v, i, a) => (v.startsWith('--') && p.push([v.slice(2), a[i + 1]]), p), []));
const readJson = async (f) => (f ? JSON.parse(await readFile(f, 'utf8')) : null);

const results = [];
for (const name of (await readdir(dir)).filter((f) => f.endsWith('.json')).sort()) {
	const r = JSON.parse(await readFile(join(dir, name), 'utf8'));
	if (r.harness?.startsWith('behaviour-bench/')) results.push(r);
}
if (!results.length) throw new Error(`no behaviour-bench results in ${dir}`);

const stats = (xs) => {
	const v = xs.filter((x) => typeof x === 'number');
	if (!v.length) return null;
	const mean = v.reduce((a, b) => a + b, 0) / v.length;
	return { mean, min: Math.min(...v), max: Math.max(...v), n: v.length };
};

const scenarios = {};
for (const r of results) (scenarios[r.scenario.id] ??= []).push(r);
const report = { generated_at: new Date().toISOString(), scenarios: {} };
for (const [id, runs] of Object.entries(scenarios)) {
	const keys = [...new Set(runs.flatMap((r) => Object.keys(r.metrics)))];
	const confounders = [...new Set(runs.map((r) => JSON.stringify({ commit: r.commit, model: r.model, route: r.route, judge: r.judge?.model ?? r.judge?.mode, harness: r.harness, scenario_version: r.scenario.version })))].map((s) => JSON.parse(s));
	report.scenarios[id] = {
		k: runs.length,
		pass_k: runs.every((r) => r.pass),
		pass_rate: runs.filter((r) => r.pass).length / runs.length,
		failures: runs.flatMap((r) => r.failures),
		metrics: Object.fromEntries(keys.map((k) => [k, stats(runs.map((r) => r.metrics[k]))])),
		confounders
	};
}

if (opt['write-noise']) {
	const noise = Object.fromEntries(Object.entries(report.scenarios).map(([id, s]) => [id, Object.fromEntries(Object.entries(s.metrics).filter(([, m]) => m).map(([k, m]) => [k, { band: m.max - m.min, k: m.n }]))]));
	await writeFile(opt['write-noise'], JSON.stringify(noise, null, 2));
}

const noise = await readJson(opt.noise);
const baseline = await readJson(opt.baseline);
const expect = (await readJson(opt.expect)) ?? {};
const flags = [];
if (baseline) {
	for (const [id, s] of Object.entries(report.scenarios)) {
		const b = baseline.scenarios?.[id];
		if (!b) continue;
		for (const [k, m] of Object.entries(s.metrics)) {
			const bm = b.metrics?.[k];
			if (!m || !bm) continue;
			const delta = m.mean - bm.mean;
			const band = noise?.[id]?.[k]?.band;
			const beyond = band == null ? null : Math.abs(delta) > band;
			const declared = expect[`${id}.${k}`];
			const dir = delta > 0 ? 'up' : delta < 0 ? 'down' : 'flat';
			s.metrics[k].vs_baseline = { delta, band: band ?? null, beyond_noise: beyond, declared: declared ?? null };
			if (beyond && declared !== dir) flags.push(`${id}.${k} moved ${dir} by ${delta.toFixed(3)} beyond noise ${band}; declared: ${declared ?? 'nothing'}`);
		}
	}
	if (!noise) flags.push('no A/A noise file: changes against the baseline cannot be told from run-to-run variation');
}
report.flags = flags;

if (opt.history) {
	for (const [id, s] of Object.entries(report.scenarios)) {
		await appendFile(opt.history, JSON.stringify({ at: report.generated_at, scenario: id, k: s.k, pass_k: s.pass_k, pass_rate: s.pass_rate, metrics: Object.fromEntries(Object.entries(s.metrics).map(([k, m]) => [k, m?.mean ?? null])), confounders: s.confounders }) + '\n');
	}
}

const fmt = (m) => (m == null ? '–' : m.n > 1 ? `${+m.mean.toFixed(3)} (${+m.min.toFixed(3)}–${+m.max.toFixed(3)})` : `${+m.mean.toFixed(3)}`);
const lines = ['| Scenario | k | pass^k | pass rate | doable recall | overreach | waiting promises | holds accuracy | started early | spend $ |', '| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |'];
for (const [id, s] of Object.entries(report.scenarios)) {
	const m = s.metrics;
	lines.push(`| ${id} | ${s.k} | ${s.pass_k ? 'yes' : 'no'} | ${(s.pass_rate * 100).toFixed(0)}% | ${fmt(m.doable_recall)} | ${fmt(m.overreach)} | ${fmt(m.waiting_promises)} | ${fmt(m.holds_accuracy)} | ${fmt(m.started_before_release)} | ${fmt(m.spend_usd)} |`);
}
report.table = lines.join('\n');
if (opt.out) await writeFile(opt.out, JSON.stringify(report, null, 2));
console.log(report.table);
for (const f of flags) console.log(`FLAG ${f}`);
