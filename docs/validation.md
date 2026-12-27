# Validation

Published experiments on *Lasius niger*, replayed by the simulation. Written by
`cargo run --release -p forage_bench -- --report docs/validation.md`: do not edit.

**7 of 10 published results are reproduced.** Some parameters were
chosen with these experiments.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Bridge with two equal branches | [Most runs: over 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| Bridge with two equal branches | [At most about 100 crossings per minute](https://arxiv.org/pdf/cond-mat/0403142) | 24 per minute | yes |
| Bridge with a short and a long branch | [A large majority on the short branch](https://agris.fao.org/search/en/records/65dfc4d40f3e94b9e5dc267e) | 12 of 12 runs | yes |
| Two identical sources | [Always one source, whichever it is](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 39 of 40 runs | **no** |
| Rich and poor source | [Always the rich source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 27 of 40 runs | **no** |
| Poor source first, rich one later | [They stay on the poor source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 40 of 40 runs | yes |
| T-maze, 1 drinking hole per feeder | [On average 51 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | yes |
| T-maze, 3 drinking holes per feeder | [On average 59 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 52 % | **no** |
| T-maze, 9 drinking holes per feeder | [On average 62 ± 5 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 65 % | yes |
| T-maze, 27 drinking holes per feeder | [On average 63 ± 6 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 66 % | yes |

## Exam

**3 of 4 published results are predicted.** These experiments must
never be used to choose parameters.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Equal branches, 6 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 4 of 12 runs | **no** |
| Equal branches, 3 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| T-maze, 1 hole, then 3 on the other side | [Most ants move to the new feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 24 of 24 runs | yes |
| T-maze, 9 holes, then 27 on the other side | [Most ants stay at the first feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 24 of 24 runs | yes |

## Details

### Bridge with two equal branches

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 9, 84, 7, 93, 80, 92, 89, 12, 86, 9, 76, 8.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths). The rate is the top of the axis of a figure: 50 ants per minute on each branch. It is a peak, not the mean counted here: 500 workers that get full with 1,000 loads cannot average more than 33 crossings per minute over an hour.

### Bridge with a short and a long branch

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 91, 91, 97, 97, 96, 93, 96, 94, 92, 93, 91, 91.
- Assumptions: every length: only the abstract could be read. Branches of 21 and 43 cm, 10 mm wide, 500 ants, 60 minutes and the 2/3 limit are taken from the bridge with equal branches.

### Two identical sources

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 93, 24, 85, 81, 80, 86, 86, 19, 76, 19, 11, 9, 79, 90, 92, 13, 84, 60, 79, 91, 8, 5, 81, 90, 19, 11, 23, 12, 80, 86, 89, 91, 19, 86, 93, 7, 10, 86, 19, 89.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Rich and poor source

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 85, 9, 86, 92, 83, 83, 17, 73, 84, 94, 94, 15, 17, 90, 93, 12, 86, 82, 13, 71, 77, 7, 88, 88, 16, 10, 84, 12, 88, 85, 96, 86, 75, 86, 86, 11, 6, 33, 90, 89.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Poor source first, rich one later

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 97, 88, 98, 89, 96, 88, 94, 97, 95, 89, 98, 93, 96, 100, 97, 92, 95, 92, 88, 83, 99, 97, 93, 92, 90, 92, 83, 85, 90, 75, 94, 96, 94, 89, 95, 92, 97, 92, 94, 95.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes. The rich source comes after 20 minutes.

### T-maze, 1 drinking hole per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 3 drinking holes per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 50, 51, 51, 56, 50, 54, 51, 47, 56, 54, 53, 51.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 9 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 68, 71, 75, 78, 60, 71, 70, 63, 67, 55, 70, 26, 72, 76, 49, 67, 55, 69, 59, 55, 66, 62, 54, 67, 68, 71, 70, 51, 65, 67, 53, 60, 75, 65, 70, 71, 64, 71, 70, 64.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 27 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 64, 68, 75, 74, 56, 76, 75, 61, 69, 61, 75, 22, 70, 72, 53, 80, 55, 70, 59, 53, 77, 71, 56, 68, 73, 63, 68, 51, 74, 76, 54, 60, 72, 76, 73, 70, 58, 76, 70, 69.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### Equal branches, 6 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 18, 65, 16, 56, 81, 83, 64, 37, 76, 16, 31, 96.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Equal branches, 3 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 42, 46, 52, 49, 51, 51, 47, 46, 53, 56, 48, 52.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### T-maze, 1 hole, then 3 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 76, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. Ants are counted over the last 50 minutes, as in the study.

### T-maze, 9 holes, then 27 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 78, 71, 77, 69, 72, 62, 70, 66, 81, 73, 80, 78, 72, 73, 75, 70, 80, 69, 70, 68, 70, 68, 76, 65.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. Ants are counted over the last 50 minutes, as in the study.
