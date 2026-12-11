// Turn each declaration an old consumer saw into type checks against the replacement module.
// The parser comes by file URL, which the flake and mise.windows.toml pin, so no run reaches npm.
const [declarations, parser] = Deno.args;
const { parse } = await import(parser);

const source = Deno.readTextFileSync(declarations);
const { program } = parse(source, { sourceType: "module", plugins: [["typescript", { dts: true }]] });
const text = node => source.slice(node.start, node.end);

// The expectations live inside the candidate module so a brand or a private class referenced
// in an old signature has the identity it will have when that consumer recompiles.
const checks = [
	'import * as $api from "./candidate.ts";', "namespace $compat {", "type Check<T, U extends T> = U;",
	"type Writable<T> = { -readonly [K in keyof T]: T[K] };",
	"type Equal<X, Y> = (<T>() => T extends X ? 1 : 2) extends (<T>() => T extends Y ? 1 : 2) ? true : false;",
	"type WriteKeys<T> = { [K in keyof T]-?: Equal<Pick<T,K>, Writable<Pick<T,K>>> extends true ? K : never }[keyof T];",
];
let index = 0;
function check(expected, actual, params = "") {
	checks.push(`type $check${index++}${params} = Check<${expected}, ${actual}>;`);
}
function generic(params = []) {
	return params.length ? `<${params.join(", ")}>` : "";
}
function checkMembers(old, next, params) {
	// Structural assignment permits missing optional properties and ignores readonly.
	check(`keyof ${next}`, `keyof ${old}`, params);
	check(`WriteKeys<${next}>`, `WriteKeys<${old}>`, params);
}
function checkCall(item, target, outer = []) {
	// TS permits dropping parameters in an assignment and treats method parameters
	// bivariantly. Type-check the calls themselves at every arity the old API allowed.
	const inner = item.typeParameters?.params ?? [];
	const params = generic([...outer, ...inner].map(text));
	const types = generic(inner.map(p => p.name.name));
	const inputs = item.params.filter(p => p.name !== "this");
	const args = [];
	const calls = [];
	const resultType = item.returnType?.typeAnnotation;
	const call = () => {
		const expr = `${target}${types}(${args.join(", ")})`;
		calls.push(resultType && resultType.type !== "TSVoidKeyword" ? `{ const $result: ${text(resultType)} = ${expr}; }` : `${expr};`);
	};
	for (const p of inputs) {
		if (p.optional || p.type === "RestElement") call();
		args.push(p.type === "RestElement" ? `...${p.argument.name}` : p.name);
	}
	call();
	checks.push(`function $call${index++}${params}(${inputs.map(text).join(", ")}) { ${calls.join(" ")} }`);
}
for (const statement of program.body) {
	const exported = statement.type === "ExportNamedDeclaration";
	if (exported && !statement.source && !statement.declaration && !statement.specifiers.length) continue;
	const item = exported ? statement.declaration : statement;
	const variable = item?.type === "VariableDeclaration" && item.declarations.length === 1 && item.declarations[0];
	const id = variable ? variable.id : item?.id;
	if (id?.type !== "Identifier") throw Error(`unsupported previous declaration: ${text(statement)}`);
	const name = id.name;
	const unique = variable && id.typeAnnotation?.typeAnnotation.operator === "unique";
	if (!exported) {
		if (!unique) checks.push(text(item));
		continue;
	}
	const old = `$old${index++}_${name}`;
	const next = `$api.${name}`;
	const params = generic(item.typeParameters?.params.map(text));
	const args = generic(item.typeParameters?.params.map(p => p.name.name));
	if (unique) {
		check("true", `typeof ${next} extends symbol ? symbol extends typeof ${next} ? false : true : false`);
		continue;
	}
	// Rename only the declaration, so all references to exported types use their current identity.
	checks.push(source.slice(statement.start, id.start) + old + source.slice(id.start + name.length, statement.end));
	if (item.type === "TSDeclareFunction") {
		check(`typeof ${old}`, `typeof ${next}`);
		checkCall(item, next);
	} else if (variable) {
		check(`typeof ${old}`, `typeof ${next}`);
	} else if (item.type === "ClassDeclaration") {
		check(`Pick<${old}${args}, keyof ${old}${args}>`, next + args, params);
		checkMembers(old + args, next + args, params);
		check(`Omit<typeof ${old}, "prototype">`, `typeof ${next}`);
		const ctors = item.body.body.filter(m => m.kind === "constructor");
		if (!ctors.length) checks.push(`function $new${index++}${params}(...args: ConstructorParameters<typeof ${old}${args}>) { return new ${next}${args}(...args); }`);
	} else if (item.type === "TSInterfaceDeclaration" || item.type === "TSTypeAliasDeclaration") {
		// Consumers can both construct these types and read them back from the runtime.
		const parameters = item.typeParameters?.params ?? [];
		for (let n = parameters.filter(p => !p.default).length; n <= parameters.length; n++) {
			const supplied = parameters.slice(0, n);
			const scope = generic(supplied.map(text));
			const actual = generic(supplied.map(p => p.name.name));
			check(old + actual, next + actual, scope);
			check(next + actual, old + actual, scope);
			checkMembers(old + actual, next + actual, scope);
		}
	} else {
		throw Error(`unsupported previous declaration: ${text(item)}`);
	}
	for (const member of item.body?.body ?? []) {
		if (["private", "protected"].includes(member.accessibility) || member.key?.type === "PrivateName") continue;
		if (member.kind === "constructor") {
			checkCall(member, `new ${next}${args}`, item.typeParameters?.params);
		} else if (member.kind === "method" && !member.optional) {
			const receiver = member.static ? next : `(null! as ${next}${args})`;
			const key = member.computed || member.key.type !== "Identifier" ? text(member.key) : JSON.stringify(member.key.name);
			checkCall(member, `${receiver}[${key}]`, item.typeParameters?.params);
		}
	}
}
console.log(checks.join("\n") + "\n}");
