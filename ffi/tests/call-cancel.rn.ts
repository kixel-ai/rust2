import * as api from "./react-native/index.ts";
import * as sibling from "./sibling/index.ts";
import { cancelSibling } from "./call-cancel.ts";

declare const process: { exit(code: number): never; stderr: { write(text: string): boolean } };

async function main(): Promise<void> {
	await api.load();
	await sibling.load();
	let release!: () => void;
	const gate = Object.assign(new Promise<void>((resolve) => (release = resolve)), {
		cancel() {
			throw new Error("Rust tried to cancel an ordinary promise");
		},
	});
	await cancelSibling(sibling.wait(gate), api.within, release);
}

main().then(
	() => process.exit(0),
	(e: unknown) => {
		process.stderr.write(`${e instanceof Error ? (e.stack ?? e.message) : String(e)}\n`);
		process.exit(1);
	},
);
