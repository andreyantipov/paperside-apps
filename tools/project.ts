/** Where things are, and how to run a program. */
import { Effect, Schema, Stream } from "effect"
import { ChildProcess, ChildProcessSpawner } from "effect/process"
import { resolve } from "node:path"

export const root = resolve(import.meta.dirname, "..")

export class CommandFailed extends Schema.TaggedError<CommandFailed>()("CommandFailed", {
  command: Schema.String,
  code: Schema.Number
}) {
  override get message() {
    return `${this.command} failed with exit code ${this.code}`
  }
}

/** Runs a program in this terminal and fails when it does. */
export const run = Effect.fn("run")(function* (command: string, args: ReadonlyArray<string>) {
  const spawner = yield* ChildProcessSpawner.ChildProcessSpawner
  const code = yield* spawner.exitCode(
    ChildProcess.make(command, args, {
      cwd: root,
      extendEnv: true,
      stdin: "inherit",
      stdout: "inherit",
      stderr: "inherit"
    })
  )
  if (code !== 0) return yield* new CommandFailed({ command: `${command} ${args[0] ?? ""}`.trim(), code })
})

/** Runs a program and returns what it prints. Fails when it does. */
export const read = Effect.fn("read")(function* (command: string, args: ReadonlyArray<string>) {
  const spawner = yield* ChildProcessSpawner.ChildProcessSpawner
  const child = yield* spawner.spawn(ChildProcess.make(command, args, { cwd: root, stderr: "inherit" }))
  const text = yield* child.stdout.pipe(Stream.decodeText, Stream.mkString)
  const code = yield* child.exitCode
  if (code !== 0) return yield* new CommandFailed({ command: `${command} ${args[0] ?? ""}`.trim(), code })
  return text.trim()
}, Effect.scoped)
