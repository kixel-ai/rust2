import { Cancelled, type Call } from "@rust2/std";

/** Rust drops a sibling binding's call before `wake` would let it finish. */
export async function cancelSibling(
	call: Call<unknown>,
	within: (polls: number, future: Promise<unknown>) => Promise<{ ok: boolean }>,
	wake: () => void,
): Promise<void> {
	Object.defineProperty(call, "cancel", {
		get() {
			throw new Error("Rust read the replaced cancel property");
		},
	});
	if ((await within(0, call)).ok) throw new Error("the sibling call finished before it was woken");
	wake();
	await call.then(
		() => {
			throw new Error("the sibling call ran after Rust dropped it");
		},
		(e: unknown) => {
			if (!(e instanceof Cancelled)) throw e;
		},
	);
}
