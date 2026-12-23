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
