# Meadow: A Shared World Where Minds Run Into Each Other

Status: **exploratory candidate, gates fixed before implementation.** No `X1`-`X7` text changes. Text above "Results" is not edited after measurement.

## Why a game

Crafter and Metamath are single-player. Interaction can only add something if one agent's behaviour changes another's problem, agents differ, and an outside judge scores the outcome. Meadow is the smallest world I could design with all three.

## Rules

- **Map:** a walled 9 x 9 grid with four bodies and 14 herbs. Two bodies cannot share a tile. Walking into someone blocks you, or shoves them if the tile behind is free, so food can be taken from under a neighbour.
- **Hidden law:** a herb has three attributes with three values each (27 kinds). Two hidden rules, each naming two attribute values, decide what is poisonous. The law changes every world. There are 351 possible laws.
- **Eating:** a good herb gives one point and is consumed. A poisonous one kills: the body is gone for ten turns and returns elsewhere.
- **Senses:** each agent sees three tiles in every direction, including who eats what and whether they survive.
- **Marks:** an agent may spend a turn labelling the herb under it *safe* or *danger*. Nothing forces the label to be true.
- **Judge:** the world alone decides points and deaths. After play, each agent sits an **exam** by itself: the average probability it gives to the truth over all 27 kinds.

## Two kinds of knowledge

What an agent ate or saw eaten is certain and prunes laws outright. What it was *told* by a mark only shifts the odds, by an amount set by its trust. This is the proposal's split between observed facts and revisable hunches.

## Agents

No learning network. Each mind keeps an exact belief over the 351 laws and has six traits between 0 and 1: `risk` (how doubtful a herb it will eat), `watch`, `mark`, `honesty`, `trust`, and `shove`. A **veteran** starts with 12 kinds already tried; a **newcomer** starts with none.

## Gates

Two hundred or more fresh worlds per contrast, paired by world, 95% intervals.

| Gate | Passes when |
|---|---|
| **M1 Interaction matters** | Newcomers who can see and be blocked by others score differently on the exam from the same newcomers alone, interval excludes 0 |
| **M2 Teaching has room** | A veteran that marks honestly raises newcomers' exam by at least 5 points over an equally visible veteran that never marks |
| **M3 Difference matters** | Four agents who start with *different* experience end with a higher exam than four clones who start with the *same* experience, equal amounts each |
| **M4 Noise does not pay** | Random marks do not raise newcomers' exam over no marks |
| **M5 Pay shapes behaviour** | Under selection, honest marking ends higher when veterans are paid for *their own* students' exams than when paid only for food, and higher than when paid for a stranger's students |
| **M6 Not trivial** | A newcomer alone ends below 90% on the exam |

If M1 or M3 fails, the world is rejected as an incubator. If M5 fails, the world may still be used for memory tests but not for claims about emergent teaching.

## Limits accepted in advance

The traits are given by hand, so selection can only find *strategies* among them. It cannot show open-ended emergence. That needs a learned policy, which is a later step.

## Results, version 1 (labels only)

One run, 1,000 worlds per contrast, seeds `0..999` and `50000..50999`. Exam points out of 100.

| Gate | Result | Verdict |
|---|---|---|
| M1 | watching others versus alone: `+9.1 [8.7, 9.6]` | **pass** |
| M2 | honest labels versus silent veterans: `+0.9 [0.5, 1.2]` | **fail** (needed 5) |
| M3 | different versus identical siblings: `+3.4`, `+4.2`, `+4.9` with 2, 4, 8 prior kinds. Without contact: `+0.3` to `+0.7` | **pass** |
| M4 | random labels versus none: `+0.0 [-0.4, 0.4]` | **pass** |
| M5 | evolved honest labelling, own students versus food pay: `0.00 [-0.01, 0.01]` | **fail** |
| M6 | newcomer alone: `83.5` | **pass** |

Watching already gives nearly everything away, and labelling costs a veteran 3.6 food out of 14. Selection was right not to teach. Raw output: `spikes/meadow/results/v1`, produced at the commit that added it.

## Amendment: version 2 (speech), fixed before its gate run

Made after seeing version 1 and after tuning on seeds `900000..900199`, so it is a second attempt and should be read as one. `spikes/meadow/results/tune.jsonl` holds every setting tried in the final tuning pass. Two earlier passes with labels never gave teaching more than 6 points, and that figure came from a faulty setting in which loners refused to eat.

- **Speech replaces labels.** A body next to another may spend its turn telling it whether one herb kind is dangerous. Nothing forces this to be true.
- **Aim.** A seventh trait. An aimed speaker keeps a model of what each listener could still believe, from what it has said and what it has seen them live through, and picks the most informative kind. An unaimed speaker says a random thing it is sure of.
- **A herb's kind can only be made out from one tile away.** People and herbs are still visible from three.
- **Setting:** two rules, identification distance 1, 60 turns, pay of 60 points for a full exam gain (unchanged from version 1). Three rules is the next harder rung.
- **Seeds:** gates `100000..100999` and `150000..150999`, selection `100000..100011`.

M1 to M6 keep their thresholds, with speech in place of labels. One gate is added:

| Gate | Passes when |
|---|---|
| **M7 Understanding the listener matters** | Aimed teaching beats equally honest unaimed teaching by at least 2 points, interval excludes 0 |
