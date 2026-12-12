/* The report must say a flaky scenario is not reliable (pass^k), tell noise from change, and flag a
 * metric that moved beyond noise in a direction nobody declared. */
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const script = new URL('../report.mjs', import.meta.url).pathname;
const result = (id, run, recall, pass, commit = 'aaa') => ({
	harness: 'behaviour-bench/1',
	scenario: { id, version: 1 },
	route: 'litellm',
	model: 'litellm/m',
	judge: { mode: 'model', model: 'j' },
	commit,
	pass,
	failures: pass ? [] : ['x'],
	metrics: { doable_recall: recall, overreach: 0 }
});
const dirWith = (rows) => {
	const d = mkdtempSync(join(tmpdir(), 'beh-'));
	rows.forEach((r, i) => writeFileSync(join(d, `${r.scenario.id}-run${i}.json`), JSON.stringify(r)));
	return d;
};
const run = (...argv) => execFileSync(process.execPath, [script, ...argv], { encoding: 'utf8' });

test('pass^k is false when any run fails, and the A/A band is the spread', () => {
	const aa = dirWith([result('S2', 1, 0.75, true), result('S2', 2, 1, true), result('S2', 3, 0.75, false)]);
	const noise = join(aa, 'noise.out');
	run(aa, '--out', join(aa, 'r.out'), '--write-noise', noise);
	const r = JSON.parse(readFileSync(join(aa, 'r.out'), 'utf8'));
	assert.equal(r.scenarios.S2.pass_k, false);
	assert.equal(+r.scenarios.S2.pass_rate.toFixed(3), 0.667);
	assert.equal(JSON.parse(readFileSync(noise, 'utf8')).S2.doable_recall.band, 0.25);
});

test('a move within noise is not flagged; beyond noise and undeclared is', () => {
	const base = dirWith([result('S2', 1, 0.5, false), result('S2', 2, 0.5, false)]);
	run(base, '--out', join(base, 'b.out'));
	const noise = join(base, 'noise.out');
	writeFileSync(noise, JSON.stringify({ S2: { doable_recall: { band: 0.25 }, overreach: { band: 0 } } }));
	const small = dirWith([result('S2', 1, 0.6, false, 'bbb')]);
	assert.doesNotMatch(run(small, '--baseline', join(base, 'b.out'), '--noise', noise), /FLAG/);
	const big = dirWith([result('S2', 1, 1, true, 'bbb')]);
	assert.match(run(big, '--baseline', join(base, 'b.out'), '--noise', noise), /FLAG S2.doable_recall moved up/);
	const expect = join(base, 'expect.out');
	writeFileSync(expect, JSON.stringify({ 'S2.doable_recall': 'up' }));
	assert.doesNotMatch(run(big, '--baseline', join(base, 'b.out'), '--noise', noise, '--expect', expect), /FLAG/);
});

test('without a noise file, a baseline comparison says it cannot tell noise from change', () => {
	const base = dirWith([result('S2', 1, 0.5, false)]);
	run(base, '--out', join(base, 'b.out'));
	const next = dirWith([result('S2', 1, 1, true, 'bbb')]);
	assert.match(run(next, '--baseline', join(base, 'b.out')), /no A\/A noise file/);
});
