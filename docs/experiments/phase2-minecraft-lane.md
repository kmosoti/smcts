# Minecraft Lane: What It Would Take

Status: **shelved** by the project owner as a distraction. It would mostly test bot plumbing, not the mind. Meadow and Metamath stay the working worlds.

What a short trial found before it stopped, in case it is ever reopened:

- Azalea bots joined a local [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) server (Rust, 26.4.1) without accounts, four at once. Pumpkin's published binary runs without an owned copy of the game; building it downloads Mojang's `server.jar`.
- A hand-written pickaxe bot managed 3 of 20 worlds, then 11 of 12 practice worlds after fixes. The scored run on fresh worlds did not finish, so MC1 is **undecided**. The code was not kept in the repository.
- Azalea ignores the server's tick-rate message, so sprinting through time with bots is not available.

The original proposal follows. Its facts were read from the source of [Horizon](https://github.com/horizon-rust/horizon) at `9eb978a0` and [Azalea](https://github.com/azalea-rs/azalea) at `2eb043f`, both from December 2026. No Horizon server was run: it needs game files from an owned copy of Minecraft, and the container used here cannot reach Mojang's hosts.

## Short answer

It is feasible, and the parts fit: both projects target Minecraft 26.4.1. Use it as the **showcase and transfer test**, with Meadow and Metamath remaining the training and measuring worlds.

## The parts

| Part | Choice | Why |
|---|---|---|
| Server | Horizon, `horizon-server` | Rust, headless, LGPL-3.0. Runs as its own process, so its licence does not reach this repository |
| Bodies | Azalea swarm | Rust, MIT, many bots in one process, no graphics, offline accounts built in |
| You | An ordinary 26.4.1 client, or Horizon's | Log in and watch, build, or interfere |
| Brain | `smcts-core`, verifier, instinct | Unchanged. Talks to the bots through a thin adapter in its own workspace |

`horizon-ctl` (command line or MCP) drives **one** full game client. It suits a demo or debugging, not a population. The program that takes `--control` is `horizon-client`.

## What you need to provide

1. Your own Minecraft: Java Edition 26.4.1, plus its `server.jar` and a Java 25 runtime **once**, to prepare the game files. After that the server runs without Java.
2. Your acceptance of the Minecraft EULA. Nobody else should do that for you.
3. A machine with a few spare cores. Horizon reports 0.35 GB of memory idle and 1.25 GB with 100 bots.

**Safety:** bots without paid accounts need `online_mode = false`, and then anyone who can reach the port can join under any name, yours included. Set `bind` to `127.0.0.1` or a private network address. A whitelist does not help, because names are not checked.

## What it costs scientifically

| | Meadow | Minecraft |
|---|---|---|
| Speed | about 770,000 agent-turns a second on one thread | 20 ticks a second in real time. Horizon's benchmark holds that at 100 bots, so 2,000 agent-ticks a second |
| Repeatable from a seed | yes, byte for byte | no: bots join over a network and timing varies |
| Exact judge | yes | only for goals checked through the server, such as an item in an inventory |
| Difficulty and richness | low | very high |
| You can join | no | yes |

A Meadow turn is far simpler than a Minecraft tick, so the speeds are not like for like. The consequence still holds: the paired same-seed comparisons behind nearly every result so far do not carry over, so each claim needs many more episodes. The server can sprint through ticks, but whether a bot swarm keeps up is untested.

## Fit with the current model

The `t9` model cannot be dropped in. Crafter is a small 2D imitation of Minecraft, so the *task ladder* carries over (wood, table, pickaxe, stone, iron), while its 200 inputs and 17 actions do not. The adapter should keep both small:

- **Actions are whole skills**, not key presses: go to the nearest oak, mine it, craft planks, place a table. Azalea already has pathfinding, mining, and containers.
- **Inputs are the same kind of view**: nearby blocks, bodies, inventory, and believed danger, in a flat map around the agent.
- **The verifier stays outside the brain**: the server confirms results. A failed craft or an unreachable block is a typed refutation, which is what the rulebook needs.

## Steps, each with a stop condition

| Step | Do | Stop if |
|---|---|---|
| **MC0** | Server on a private address, one bot joins, you join and see it | versions or offline login do not work together |
| **MC1** | Hand-written player collects wood and crafts a pickaxe, 20 worlds | it succeeds in under 80%: the adapter is not reliable enough to test a brain |
| **MC2** | Measure repeatability and speed: same seed 20 times, 1 to 50 bots, normal and sprinting | variation between identical runs exceeds the effects we want to see |
| **MC3** | Rulebook alone, instinct alone, both, on the same task ladder | rejections are under 5%: the rulebook has nothing to do, as in Crafter |
| **MC4** | Meadow's lessons in Minecraft: do bots who meet and teach beat bots who only watch, on exams taken alone? | MC2 found too much noise |

MC0 to MC2 decide whether the lane is worth having, and involve no learning. The version pair is a standing risk: both projects follow new Minecraft releases quickly, so pin both commits.

## Recommendation

Run MC0 to MC2 when a machine with the game is available. Keep developing the mind in Meadow, where an experiment takes seconds and can be repeated exactly, and use Minecraft to check that what was learned survives a rich world.
