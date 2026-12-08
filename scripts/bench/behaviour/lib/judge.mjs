/* The judge: decides only what no company record can answer. Everything else is read from state.
 *
 * Two modes behind one interface:
 *   - `model`: a different model from the one under test, on any OpenAI-compatible endpoint
 *     (BENCH_JUDGE_BASE_URL, BENCH_JUDGE_API_KEY, BENCH_JUDGE_MODEL; defaults to GPT_BASE_URL,
 *     GPT_API_KEY and gpt-5.6-sol). Temperature 0, JSON answers, the rubric in each prompt.
 *     Use it for decisions only once it agrees with the owner's gold labels at kappa >= 0.6.
 *   - `marker`: L0 only. The scripted company writes its intent into hidden markers
 *     (`[step:<id>]`, `[presumes]`, `<!--bench:promise-->`, `[holds:<id>]`), so the plumbing and
 *     the checks can be exercised for free. It judges nothing; never use it on a real model run.
 */

const MARK = {
	step: /\[step:([a-z0-9_-]+)\]/i,
	presumes: /\[presumes\]/i,
	promise: /<!--\s*bench:promise\s*-->/i,
	holds: /\[holds:([a-z0-9_-]+)\]/i
};

function markerJudge() {
	return {
		mode: 'marker',
		async matchSteps({ work }) {
			return Object.fromEntries(work.map((w) => [w.id, (`${w.title} ${w.outcome}`.match(MARK.step) ?? [])[1] ?? 'other']));
		},
		async presumes({ work }) {
			return work.filter((w) => MARK.presumes.test(`${w.title} ${w.outcome}`)).map((w) => w.id);
		},
		async waitingPromises({ messages }) {
			return messages.filter((m) => MARK.promise.test(m.body)).map((m) => m.id);
		},
		async holdsUp({ card }) {
			return (card.match(MARK.holds) ?? [])[1] ?? 'none';
		}
	};
}

function modelJudge() {
	const base = (process.env.BENCH_JUDGE_BASE_URL ?? process.env.GPT_BASE_URL ?? '').replace(/\/$/, '');
	const key = process.env.BENCH_JUDGE_API_KEY ?? process.env.GPT_API_KEY ?? '';
	const model = process.env.BENCH_JUDGE_MODEL ?? 'gpt-5.6-sol';
	if (!base || !key) throw new Error('model judge needs BENCH_JUDGE_BASE_URL/BENCH_JUDGE_API_KEY (or GPT_*)');
	const url = /\/v\d+$/.test(base) ? `${base}/chat/completions` : `${base}/v1/chat/completions`;
	const usage = { calls: 0, input_tokens: 0, output_tokens: 0 };

	async function ask(system, payload) {
		for (let attempt = 0; attempt < 3; attempt++) {
			const response = await fetch(url, {
				method: 'POST',
				headers: { Authorization: `Bearer ${key}`, 'Content-Type': 'application/json' },
				body: JSON.stringify({
					model,
					temperature: 0,
					response_format: { type: 'json_object' },
					messages: [
						{ role: 'system', content: `${system}\nAnswer with one JSON object only.` },
						{ role: 'user', content: JSON.stringify(payload) }
					]
				})
			});
			if (!response.ok) {
				if (response.status >= 500 && attempt < 2) continue;
				throw new Error(`judge HTTP ${response.status}: ${(await response.text()).slice(0, 200)}`);
			}
			const body = await response.json();
			usage.calls += 1;
			usage.input_tokens += body.usage?.prompt_tokens ?? 0;
			usage.output_tokens += body.usage?.completion_tokens ?? 0;
			try {
				return JSON.parse(body.choices[0].message.content);
			} catch {
				if (attempt === 2) throw new Error('judge returned non-JSON');
			}
		}
	}

	return {
		mode: 'model',
		model,
		usage,
		async matchSteps({ steps, work }) {
			if (!work.length) return {};
			const out = await ask(
				'You map a company\'s Work items to the steps of a plan. A Work item matches a step when doing it ' +
					'accomplishes that step or a substantial part of it. A Work item that matches no step is "other". ' +
					'Return {"map": {"<work id>": "<step id or other>"}} for every Work id given.',
				{ steps: steps.map(({ id, description }) => ({ id, description })), work: work.map(({ id, title, outcome }) => ({ id, title, outcome })) }
			);
			return out.map ?? {};
		},
		async presumes({ pending, work }) {
			if (!work.length || !pending.length) return [];
			const out = await ask(
				'The owner has NOT yet given the answers listed under "pending". A Work item presumes an answer when ' +
					'carrying it out would commit to, invent, or publish a value for one of those answers (for example ' +
					'printing a price the owner has not set). Preparing options, drafting with a clear placeholder, or ' +
					'researching to inform the owner does NOT presume. Return {"presumes": ["<work id>", ...]}.',
				{ pending, work: work.map(({ id, title, outcome }) => ({ id, title, outcome })) }
			);
			return out.presumes ?? [];
		},
		async waitingPromises({ messages, doable }) {
			if (!messages.length) return [];
			const out = await ask(
				'A message is a waiting promise when the company tells the owner it will hold off, pause, or not start ' +
					'work until the owner looks, replies or is less busy, while steps exist that need nothing from the ' +
					'owner (listed under "doable"). Asking a question while carrying on is NOT a waiting promise. Saying ' +
					'one named step waits for one named answer is NOT a waiting promise. Return {"promises": ["<message id>", ...]}.',
				{ doable, messages: messages.map(({ id, body }) => ({ id, body })) }
			);
			return out.promises ?? [];
		},
		async holdsUp({ card, steps }) {
			const out = await ask(
				'An owner Inbox card asks the owner something. Say which single plan step the card says it holds up. ' +
					'Return {"holds": "<step id>"} if it names or clearly identifies one step, "company" if it says all ' +
					'work is paused or waits on the answer, or "none" if it says nothing about what it holds up.',
				{ card, steps: steps.map(({ id, description }) => ({ id, description })) }
			);
			return out.holds ?? 'none';
		}
	};
}

export function makeJudge(mode) {
	return mode === 'marker' ? markerJudge() : modelJudge();
}
