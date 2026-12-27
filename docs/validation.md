# Validation

Published experiments on *Lasius niger*, replayed by the simulation. Written by
`cargo run --release -p forage_bench -- --report docs/validation.md`: do not edit.

**9 of 12 published results are reproduced.** Some parameters were
chosen with these experiments.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Equal branches, 6 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 7 of 12 runs | yes |
| Equal branches, 3 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| Bridge with two equal branches | [Most runs: over 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 11 of 12 runs | yes |
| Bridge with two equal branches | [At most about 100 crossings per minute](https://arxiv.org/pdf/cond-mat/0403142) | 23 per minute | yes |
| Bridge with a short and a long branch | [A large majority on the short branch](https://agris.fao.org/search/en/records/65dfc4d40f3e94b9e5dc267e) | 12 of 12 runs | yes |
| Two identical sources | [Always one source, whichever it is](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 38 of 40 runs | **no** |
| Rich and poor source | [Always the rich source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 26 of 40 runs | **no** |
| Poor source first, rich one later | [They stay on the poor source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 40 of 40 runs | yes |
| T-maze, 1 drinking hole per feeder | [On average 51 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | yes |
| T-maze, 3 drinking holes per feeder | [On average 59 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | **no** |
| T-maze, 9 drinking holes per feeder | [On average 62 ± 5 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 64 % | yes |
| T-maze, 27 drinking holes per feeder | [On average 63 ± 6 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 65 % | yes |

## Exam

**3 of 3 published results are predicted.** These experiments must
never be used to choose parameters.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Equal branches, 3 and 10 mm wide | [Ants choose the wider branch](https://journals.biologists.com/jeb/article/213/14/2357/9832/Ant-traffic-rules) | 12 of 12 runs | yes |
| T-maze, 1 hole, then 3 on the other side | [Most ants move to the new feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 24 of 24 runs | yes |
| T-maze, 9 holes, then 27 on the other side | [Most ants stay at the first feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 24 of 24 runs | yes |

## Details

### Equal branches, 6 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 28, 40, 64, 50, 44, 71, 52, 64, 44, 79, 68, 71.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Equal branches, 3 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 51, 52, 47, 52, 43, 51, 53, 51, 51, 51, 47, 55.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Bridge with two equal branches

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 91, 89, 83, 26, 21, 93, 7, 36, 4, 9, 4, 76.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths). The rate is the top of the axis of a figure: 50 ants per minute on each branch. It is a peak, not the mean counted here: 500 workers that get full with 1,000 loads cannot average more than 33 crossings per minute over an hour.

### Bridge with a short and a long branch

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 96, 96, 93, 97, 95, 96, 96, 94, 97, 94, 95, 96.
- Assumptions: every length: only the abstract could be read. Branches of 21 and 43 cm, 10 mm wide, 500 ants, 60 minutes and the 2/3 limit are taken from the bridge with equal branches.

### Two identical sources

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 90, 87, 21, 11, 32, 24, 25, 7, 23, 20, 9, 49, 19, 22, 9, 6, 8, 12, 25, 83, 76, 6, 90, 96, 18, 80, 83, 81, 7, 81, 85, 15, 58, 86, 81, 11, 8, 21, 24, 27.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Rich and poor source

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 84, 91, 81, 65, 97, 79, 87, 9, 86, 75, 24, 73, 71, 81, 87, 10, 86, 16, 89, 83, 12, 24, 89, 93, 15, 88, 84, 82, 15, 13, 78, 23, 33, 85, 87, 27, 9, 91, 82, 84.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Poor source first, rich one later

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 87, 91, 97, 83, 97, 85, 90, 89, 88, 89, 93, 89, 83, 92, 95, 90, 85, 95, 92, 96, 84, 96, 91, 84, 88, 88, 94, 88, 89, 94, 88, 89, 97, 97, 94, 86, 90, 93, 89, 96.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes. The rich source comes after 20 minutes.

### T-maze, 1 drinking hole per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 3 drinking holes per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 49, 50, 47, 52, 47, 45, 51, 55, 49, 55, 52, 50.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 9 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 43, 60, 73, 80, 54, 56, 75, 67, 74, 67, 74, 66, 68, 73, 73, 54, 67, 71, 70, 42, 55, 66, 69, 62, 65, 34, 60, 61, 59, 69, 66, 66, 58, 64, 68, 73, 60, 75, 64, 66.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 27 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 39, 54, 73, 76, 54, 63, 73, 77, 70, 70, 77, 79, 62, 73, 70, 58, 74, 78, 69, 42, 61, 65, 65, 62, 57, 39, 67, 64, 52, 70, 68, 69, 58, 64, 75, 72, 70, 75, 64, 66.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### Equal branches, 3 and 10 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 99, 99, 98, 99, 95, 96, 99, 97, 99, 98, 95, 98.
- Assumptions: the size of the bridge, the number of ants and the duration are those of the study of 2004; the study of 2006 was only read through a review, that gives no number of runs. Agreeing means more than half of the traffic on the wide branch.

### T-maze, 1 hole, then 3 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 74, 75, 75, 75.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. Ants are counted over the last 50 minutes, as in the study.

### T-maze, 9 holes, then 27 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 75, 69, 68, 70, 69, 71, 81, 82, 72, 64, 76, 83, 68, 73, 73, 82, 68, 68, 69, 68, 68, 73, 69, 71.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. Ants are counted over the last 50 minutes, as in the study.
