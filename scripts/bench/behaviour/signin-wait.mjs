#!/usr/bin/env node
/* Wait until the dev stack's model broker holds the owner's Claude sign-in. The sign-in itself is
 * the owner's to do, in the cockpit (it stays in this checkout's broker profile, so once is enough):
 *
 *   node signin-wait.mjs --broker http://127.0.0.1:<7789+offset> --token-file <profile>/auth-broker.token \
 *     --page <cockpit accounts page> [--wait 1800]
 *
 * Reads the broker's bearer from its token file and never prints it, nor any credential. */
import { readFile } from 'node:fs/promises';

const args = Object.fromEntries(
	process.argv.slice(2).reduce((p, v, i, a) => (v.startsWith('--') && p.push([v.slice(2), a[i + 1]]), p), [])
);
if (new URL(args.broker).hostname !== '127.0.0.1') throw new Error('--broker must be the local dev broker');
const waitS = Number(args.wait ?? 1800);
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

async function signedIn() {
	const token = (await readFile(args['token-file'], 'utf8').catch(() => '')).trim();
	if (token.length < 32) return false;
	const response = await fetch(`${args.broker}/v1/snapshot`, { headers: { authorization: `Bearer ${token}` } }).catch(() => null);
	if (!response?.ok) return false;
	const rows = (await response.json()).credentials ?? [];
	return rows.some((row) => row.provider === 'anthropic' && row.credential?.type === 'oauth');
}

if (await signedIn()) {
	console.log('Claude sign-in present in the broker profile.');
	process.exit(0);
}
console.log(`\nSIGN-IN NEEDED: open ${args.page} and sign in to Claude (Connections).`);
console.log(`Waiting up to ${Math.round(waitS / 60)} minutes; this is needed once per checkout.\n`);
const until = Date.now() + waitS * 1000;
while (Date.now() < until) {
	await pause(10_000);
	if (await signedIn()) {
		console.log('Claude sign-in present in the broker profile.');
		process.exit(0);
	}
}
console.error('no Claude sign-in arrived; stopping');
process.exit(3);
