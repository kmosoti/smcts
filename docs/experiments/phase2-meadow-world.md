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

## Results, version 2 (speech)

One run on the fixed seeds, 1,000 worlds per contrast.

| Gate | Result | Verdict |
|---|---|---|
| M1 | watching others versus alone: `+6.4 [5.9, 6.8]` | **pass** |
| M2 | honest aimed speech versus silent veterans: `+7.7 [7.3, 8.0]` | **pass** |
| M3 | different versus identical siblings: `+4.0`, `+6.8`, `+7.0`. Without contact: `+0.3` to `+0.7` | **pass** |
| M4 | random speech versus silence: `+1.9 [1.5, 2.3]` | **fail** |
| M5 | evolved honest speech, own students versus food pay: `-0.01 [-0.01, 0.00]` | **fail** |
| M6 | newcomer alone: `83.2` | **pass** |
| M7 | aimed versus unaimed teaching: `+4.5 [4.2, 4.8]` | **pass** |

M1 and M3 pass, so the world is not rejected. M5 failed, so under the rule fixed in advance this version supports memory and teaching tests but no claim about *emergent* teaching. The follow-up below was designed after seeing this and is exploratory.

## Follow-up (exploratory, after the gates)

### The exam could be gamed

M4 failed because of the exam, not the world. Averaging the probability given to the truth rewards sounding certain, so confident nonsense scored better than honest doubt. The Brier rule, under which an honest belief is always the best answer, removes the effect. Fresh seeds `300000+`:

| Contrast | First exam | Brier exam |
|---|---|---|
| Random speech versus silence | `+1.9` | `-0.1 [-0.4, 0.2]` |
| Lies versus silence | `-2.0` | `-4.2 [-4.6, -3.9]` |
| Honest aimed speech versus silence | `+7.7` | `+4.4 [4.2, 4.5]` |
| Aimed versus unaimed teaching | `+4.5` | `+2.4 [2.2, 2.5]` |

The Brier scale is tighter: watching scores 94.8 and being taught scores 99.1 out of 100, so teaching removes about 84% of the error that watching leaves. Veterans pay about 3 of 14 food for it. Newcomers who hear speech but ignore it gain nothing, so the benefit is in what is said.

### Teaching evolves when teachers are paid enough for their own students

M5 failed because 60 points of pay was worth less than the food given up. Forty generations, 24 populations per cell over two seed sets, Brier exam. "Working" means information gets through on average (talk x honesty x trust above 0.1, both rescaled to -1..1); that cut-off was chosen after looking.

| Pay per full exam gain | Paid for own students | Paid for strangers' students | Food only |
|---|---|---|---|
| 960 | **15 of 24 working** (11 honest, 4 inverted) | 0 of 24 | 0 of 24 |
| 3,840 | **14 of 24 working** (12 honest, 2 inverted) | 1 of 24, and 6 that mislead | 0 of 24 |

At 60 no population of 12 got there, and at 240 one of 12 did. The strangers column has the same kind of pay without the link to teaching, so the link is what matters, not the money.

**Six populations evolved an inverted code.** Speakers nearly always say the opposite of the truth (honesty 0.02 to 0.16) and listeners have learned to flip it (trust 0.04 to 0.32). Inside the group it works. To an outsider every sentence is a lie. Averaging over populations hid this completely: mean honesty looked like a coin toss.

## What this teaches the incubator

1. **Meeting is what makes difference useful.** Separate siblings gain almost nothing from having different pasts until they share a world.
2. **Watching gives most of the easy knowledge away.** Teaching earns its cost only for what behaviour does not show.
3. **A good teacher models the listener.** Choosing what to say by what the listener lacks beats saying random true things, at the same honesty.
4. **Pay a teacher for its own student's solo exam**, and enough to cover the cost.
5. **Score with a proper rule.** Any exam that rewards confidence will breed confident nonsense.
6. **Test with outsiders.** Without a listener from another population, or a verifier reading the messages, a private code looks like success from the inside and like lying from the outside.

## Not shown

The traits were designed by hand, so selection found strategies and conventions, not new abilities. There is no neural network here. Nothing here shows open-ended emergence, or that these results carry over to larger worlds or to language.

## Next step

Replace the hand-made policy with a small learned one, keep the exact belief tracker as the reference to beat, use three rules, and add an outsider exam. That is `X10`, with arm (c) paid as in point 4.

## Amendment: version 3, scale and the learned instinct (fixed before its implementation)

Two aims: a world that grows without losing what versions 1 and 2 showed, and a first test of the project's own neural model inside it.

**Scale.** Map side, number of bodies, herbs, and turns become settings. Density stays that of the 9 x 9 map unless stated (4 bodies and 14 herbs per 81 tiles). Senses stay local, so cost per agent should not depend on map size.

**Regions.** A larger copy of the same map contains nothing new. The map can therefore be split into regions, each with its own hidden law. Nobody can visit them all, the exam covers every region, and agents may tell each other about places the listener has not seen.

**Instinct.** The existing `smcts-jepa` model, unchanged: 200 inputs, 17 action slots, policy head. The inputs are a 7 x 7 view centred on the agent, four channels per tile (herb, believed danger, body, wall), plus four summary values. The view never mentions map size. It is trained by imitation of the hand-made player on 9 x 9 maps only, and picks actions by sampling its policy. It does not plan. The exact belief tracker still supplies the danger values.

**Denoising.** In the `t9` checkpoint `input_noise_std` is 0, and the "denoiser" head predicts the size of the model's own prediction error. It has never been trained to see through noise. Here *fog* adds Gaussian noise to the 200 inputs, and a model trained with input noise is compared with one trained without.

| Gate | Passes when |
|---|---|
| **S1 No regression** | The recorded version 1 gates, version 2 gates, and Brier gates reproduce byte for byte after the rewrite |
| **S2 Cost** | Time per agent-turn on a 65 x 65 map is at most twice that on 9 x 9, same density, one region |
| **S3 Discoveries survive scale** | At 33 x 33 under the Brier exam: watching beats alone, taught beats watching, aimed beats unaimed, different siblings beat clones (8 kinds each), all with intervals above 0; and random speech does not beat silence |
| **S4 Bigger means more to say** | At 33 x 33 and 180 turns, speech minus silence is larger with nine regions than with one, interval above 0 |
| **O1 Outsider exam** | Every evolved population with an inverted code (`understood > 0.1`, honesty below 0.5) leaves an outside honest-trusting newcomer worse off than silent veterans do, and no honest working population does |
| **N1 Instinct works** | It earns at least 80% of the hand-made player's food at 9 x 9 |
| **N2 Instinct transfers** | At 33 x 33 and 65 x 65 that share is at most 10 points lower than at 9 x 9, with no retraining |
| **N3 Denoising helps** | At fog 0.5 the noise-trained instinct earns more food than the clean-trained one, interval above 0, and loses at most 10% of its food at fog 0 |
| **N4 Rulebook helps** | Forbidding impossible moves and herbs believed too dangerous lowers deaths, interval below 0, without lowering food |

Neural gates use three training seeds and must hold for each. Seeds: scale from `500000`, outsider from `300000` (the recorded populations), training from `600000`, neural evaluation from `700000`. None overlap the project's sealed ranges.

## Results, version 3 (scale and the learned instinct)

| Gate | Result | Verdict |
|---|---|---|
| S1 No regression | versions 1, 2, and Brier gates byte-identical after the rewrite | **pass** |
| S2 Cost | 1.33 against 1.03 microseconds per agent-turn, ratio 1.3 | **pass** |
| S3 Survive scale | at 33 x 33: watching `+3.5 [3.0, 4.0]`, taught `+3.6 [3.5, 3.7]`, aimed `+2.1 [1.9, 2.2]`, siblings `+3.4 [2.9, 3.8]`, babble `-0.3 [-0.5, -0.0]` | **pass** |
| S4 More to say | speech is worth `+3.3` with nine regions, `+0.4` with one: difference `+2.9 [2.8, 3.0]` | **pass** |
| O1 Outsider exam | all four inverted populations harm the outsider (`-2.5` to `-4.2`), none of the 11 honest ones does (`+1.0` to `+4.1`) | **pass** |
| N1 Instinct works | 92% to 93% of the hand-made player's food, three seeds | **pass** |
| N2 Transfers | 91% to 94% at 33 x 33, 92% to 95% at 65 x 65, no retraining | **pass** |
| N3 Denoising | in fog `-0.6` to `-0.7` food; in clear view it loses about 44% | **fail** |
| N4 Rulebook | food rises `+0.8` to `+1.2` for every seed; deaths fall for two seeds, but one interval is `[-0.08, 0.01]` | **fail** |

N1, N2, and N4 are judged on the model trained without noise. The noise-trained one reaches only about half the hand-made player's food. O1 pools the recorded populations at seeds `300000` and `400000`, 24 in all.

A 257 x 257 map with 3,262 bodies plays 60 turns in 0.4 seconds on one thread. The model has 175,380 weights and trains in about 25 seconds on this container's CPU.

Choosing the single most likely move instead of sampling costs more than half the food: the model stands still doing something impossible on 55% of turns.

## Follow-up (exploratory): why denoising failed, and what works

Fixed heavy noise on every lesson meant the model never saw a clear view. The follow-up trains on each lesson twice, once clear and once through fog of random strength. The comparison model gets two clear copies, so both train for equally many steps. Three seeds, 200 worlds each.

| Fog | Agrees with teacher, clear only | Clear and foggy | Food gain, no rulebook | Food gain, with rulebook |
|---|---|---|---|---|
| 0 | 65-66% | 67% | `-0.1` to `+0.4` | `-0.3` to `0.0` |
| 0.25 | 44-45% | **61%** | `+0.7` to `+0.9` | `+0.6` to `+0.7` |
| 0.5 | 29-30% | **44-45%** | `+0.3` to `+0.6` | `-0.1` to `+0.4` |

At fog 0.25 every interval is above 0. At 0.5 with the rulebook, one seed of three is not. Without the rulebook the denoised model also dies more in fog, by 0.2 to 0.35 deaths per agent. With it, that disappears. So the two halves are complementary here: denoising makes the instinct act, and the rulebook keeps it from acting on what is already known to be deadly.

The rulebook's own belief is not fogged, only the model's inputs are. A test where the symbolic side is also uncertain is still to be done.

**For the main model:** `t9` was trained with `input_noise_std = 0`, and the existing option applies the same noise to every sample, which is the version that failed here. Mixing clear and varied noise needs no change to the network, only to how batches are built.

## Not shown by version 3

- The model imitates a hand-made player. It has not discovered anything by itself, and it was not used to plan.
- One small network, on a small world. Nothing here says the `t9` checkpoint itself can play Meadow: it was trained on Crafter and Zendo and was not used.

## Amendment: the noise gauge (fixed before its implementation)

**What the noise means.** The project owner's intent, which the version 3 text above misread: the denoiser head is not meant to clean up a noisy picture. Its output *is* the noise the world has for the model. The better the model understands what happens next, the less noise. That is what the head is trained on, the size of its own prediction error, so it is a **gauge of understanding**. Version 3's fog tests are about robust senses, a separate matter.

Today the planner adds this gauge as a *penalty*, so it avoids what it does not understand. A learner may need the opposite.

**A known trap.** Some things can never be predicted, such as static on a screen. A gauge of raw error stays high there for ever, and an agent drawn to it stares at static. What separates the two is whether the noise *falls with experience*.

Lessons for these gates add two kinds of rare episodes, each marked by one input: *mirrored* ones, where steps go the opposite way (strange but learnable), and *static* ones, where the wall channel of the outcome is random (never learnable). "Reading" means the head's output for a state and an action.

| Gate | Passes when |
|---|---|
| **U1 The gauge is true** | On unseen ordinary games, readings and actual prediction errors have a rank correlation of at least 0.3 |
| **U2 It falls with learning** | Mean reading on unseen ordinary games is lower after full training than after one eighth of it |
| **U3 It senses open questions** | For eating a herb, readings are higher when the danger is open (belief between 0.1 and 0.9) than when it is settled, interval above 0 |
| **U4 Progress beats raw noise** | From one eighth to full training, readings fall by a larger share in mirrored episodes than in static ones |
| **U5 Curiosity helps learning** | A lone newcomer drawn toward high readings ends with a better exam than one that avoids them, interval above 0 |

Three training seeds, each gate must hold for every seed. Training seeds from `1610000`, evaluation from `1710000`.

### Results

Replay with `meadow gauge 1 2 1 0 60 1` (feature `instinct`); output in `spikes/meadow/results/v4/gauge.jsonl`.

| Gate | Seeds 1, 2, 3 | Verdict |
|---|---|---|
| **U1** | rank correlation 0.69, 0.70, 0.69 | **pass** |
| **U2** | reading falls 1.6%, falls 6.4%, *rises* 2.4% | **fail** |
| **U3** | open danger reads higher by 0.72, 0.58, 0.65, all intervals above 0 | **pass** |
| **U4** | mirrored readings rise 5%, 17%, 38%; static ones fall 13%, 13%, 7% | **fail** |
| **U5** | curious exam *lower* by 1.4, 1.5, 1.0 points, all intervals below 0 | **fail**, reversed |

**The gauge is honest, but its scale moves.** Added after seeing U2 fail, so exploratory: the model builds its own latent space, and that space stretches as it learns, so one unit of error early is not one unit late. Divided by the error of always guessing the average outcome, readings on ordinary games fall in every seed: 0.62 to 0.49, 0.65 to 0.50, 0.62 to 0.49. The true error does the same. "The more it understands, the less noise" holds once the noise is measured against a constant guess. Raw readings must not be compared between checkpoints.

**U4 did not test what it meant to.** Twelve mirrored episodes in 264 were too few to learn from: the model's true error on them rose, and the gauge rose with it. Static readings fell because the model learned to guess the average of the randomness. Whether progress separates the learnable from the unlearnable is still open.

**Raw curiosity costs a little here.** Drawn to high readings, a lone newcomer eats less and learns slightly less. The exam is already near 92, so there is little left to be curious about. This does not show that avoidance is right for harder worlds, and the planner's penalty stays as it is.
