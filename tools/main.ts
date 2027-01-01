/** Every command of this repository. */
import { NodeRuntime, NodeServices } from "@effect/platform-node"
import { Effect } from "effect"
import { Command } from "effect/cli"
import { buildApps, check, fix } from "./apps.ts"

const command = <E, R>(name: string, description: string, effect: Effect.Effect<void, E, R>) =>
  Command.make(name, {}, () => effect).pipe(Command.withDescription(description))

Command.make("paperside-apps").pipe(
  Command.withSubcommands([
    command("build", "Build the apps and the registry", buildApps),
    command("check", "Build and test everything", check),
    command("fix", "Format the code", fix)
  ]),
  Command.run({ version: "0.0.0" }),
  Effect.provide(NodeServices.layer),
  NodeRuntime.runMain
)
