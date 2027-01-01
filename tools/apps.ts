/** Builds every app of this repository into one file each, and the registry that names them. */
import { createHash } from "node:crypto"
import { Effect, FileSystem, Schema } from "effect"
import { read, root, run } from "./project.ts"

const target = "wasm32-unknown-unknown"

/** `app.json`, next to the crate of an app. */
const About = Schema.Struct({
  id: Schema.String,
  name: Schema.String,
  summary: Schema.String,
  actions: Schema.optionalKey(Schema.Array(Schema.String)),
  texts: Schema.optionalKey(Schema.Boolean),
  today: Schema.optionalKey(Schema.Boolean)
})

const Crates = Schema.Struct({
  packages: Schema.Array(Schema.Struct({ name: Schema.String, version: Schema.String, manifest_path: Schema.String }))
})

/** A length as WebAssembly writes it: seven bits in each byte, the lowest first. */
const number = (value: number): ReadonlyArray<number> =>
  value < 0x80 ? [value] : [(value & 0x7f) | 0x80, ...number(value >>> 7)]

/** The app with a section that says what it is. Picco reads it without running the app. */
const withManifest = (wasm: Uint8Array, manifest: unknown) => {
  const bytes = new TextEncoder()
  const [name, json] = [bytes.encode("paperside"), bytes.encode(JSON.stringify(manifest))]
  const content = [...number(name.length), ...name, ...json]
  return Buffer.concat([wasm, Uint8Array.from([0, ...number(content.length), ...content])])
}

const buildOne = Effect.fn("buildOne")(function* (crate: (typeof Crates.Type)["packages"][number], out: string) {
  const files = yield* FileSystem.FileSystem
  const folder = crate.manifest_path.replace(/\/Cargo\.toml$/, "")
  const json = yield* files.readFileString(`${folder}/app.json`)
  const about = yield* Schema.decodeUnknownEffect(Schema.fromJsonString(About))(json)
  const icon = (yield* files.readFileString(`${folder}/icon.txt`)).trimEnd().split("\n")
  const { summary, ...own } = about
  const manifest = { ...own, version: crate.version, icon }
  const built = yield* files.readFile(`${root}/target/${target}/release/${crate.name.replaceAll("-", "_")}.wasm`)
  const app = withManifest(built, manifest)
  const file = `${about.id}-${crate.version}.wasm`
  yield* files.writeFile(`${out}/${file}`, app)
  yield* Effect.log(`${about.name} ${crate.version}: ${Math.ceil(app.length / 1024)} KB`)
  const sha256 = createHash("sha256").update(app).digest("hex")
  return { ...manifest, summary, file, size: app.length, sha256 }
})

export const buildApps = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const json = yield* read("cargo", ["metadata", "--no-deps", "--format-version", "1"])
  const { packages } = yield* Schema.decodeUnknownEffect(Schema.fromJsonString(Crates))(json)
  const crates = packages.filter((crate) => crate.manifest_path.startsWith(`${root}/apps/`))
  const chosen = crates.flatMap((crate) => ["-p", crate.name])
  // The Rust of Paperside has no finished standard library for WebAssembly, so it is built along.
  yield* run("cargo", ["build", "--release", "--lib", ...chosen, "--target", target, "-Zbuild-std=std,panic_abort"])
  const out = `${root}/build`
  yield* files.remove(out, { recursive: true, force: true })
  yield* files.makeDirectory(out, { recursive: true })
  const apps = yield* Effect.forEach(crates, (crate) => buildOne(crate, out))
  yield* files.writeFileString(`${out}/registry.json`, JSON.stringify({ name: "Paperside", apps }, null, 2) + "\n")
})

export const check = Effect.gen(function* () {
  const quick = [run("oxfmt", ["--check"]), run("tsc", ["--noEmit"]), run("cargo", ["fmt", "--check"])]
  yield* Effect.all(quick, { concurrency: 3 })
  yield* buildApps
  yield* run("cargo", ["clippy", "--quiet", "--all-targets", "--", "--deny", "warnings"])
  yield* run("cargo", ["test", "--quiet"])
})

export const fix = Effect.andThen(run("oxfmt", []), run("cargo", ["fmt"]))
