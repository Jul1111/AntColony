# Validation

Published experiments on *Lasius niger*, replayed by the simulation. Written by
`cargo run --release -p forage_bench -- --report docs/validation.md`: do not edit.

**9 of 12 published results are reproduced.** Some parameters were
chosen with these experiments.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Equal branches, 6 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 10 of 12 runs | yes |
| Equal branches, 3 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| Bridge with two equal branches | [Most runs: over 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 11 of 12 runs | yes |
| Bridge with two equal branches | [At most about 100 crossings per minute](https://arxiv.org/pdf/cond-mat/0403142) | 27 per minute | yes |
| Bridge with a short and a long branch | [A large majority on the short branch](https://agris.fao.org/search/en/records/65dfc4d40f3e94b9e5dc267e) | 12 of 12 runs | yes |
| Two identical sources | [Always one source, whichever it is](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 39 of 40 runs | **no** |
| Rich and poor source | [Always the rich source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 34 of 40 runs | **no** |
| Poor source first, rich one later | [They stay on the poor source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 40 of 40 runs | yes |
| T-maze, 1 drinking hole per feeder | [On average 51 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | yes |
| T-maze, 3 drinking holes per feeder | [On average 59 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | **no** |
| T-maze, 9 drinking holes per feeder | [On average 62 ± 5 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 59 % | yes |
| T-maze, 27 drinking holes per feeder | [On average 63 ± 6 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 59 % | yes |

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
- Percentage on the first side, run by run: 64, 58, 46, 68, 57, 43, 55, 68, 46, 43, 36, 54.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Equal branches, 3 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 49, 49, 49, 45, 50, 52, 45, 49, 41, 46, 56, 52.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Bridge with two equal branches

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 82, 69, 22, 20, 57, 84, 84, 74, 19, 83, 19, 18.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths). The rate is the top of the axis of a figure: 50 ants per minute on each branch. It is a peak, not the mean counted here: 500 workers that get full with 1,000 loads cannot average more than 33 crossings per minute over an hour.

### Bridge with a short and a long branch

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 87, 89, 90, 91, 90, 87, 92, 88, 90, 85, 91, 92.
- Assumptions: every length: only the abstract could be read. Branches of 21 and 43 cm, 10 mm wide, 500 ants, 60 minutes and the 2/3 limit are taken from the bridge with equal branches.

### Two identical sources

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 78, 86, 14, 14, 19, 83, 53, 86, 26, 11, 12, 86, 12, 29, 81, 23, 11, 16, 15, 20, 11, 16, 14, 84, 12, 92, 19, 75, 16, 15, 22, 22, 20, 32, 85, 7, 12, 15, 86, 16.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Rich and poor source

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 100, 97, 93, 94, 98, 100, 99, 33, 99, 41, 98, 98, 89, 98, 100, 98, 95, 95, 96, 99, 52, 45, 96, 99, 99, 97, 95, 98, 88, 96, 45, 95, 99, 98, 99, 42, 92, 87, 100, 87.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Poor source first, rich one later

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 91, 88, 96, 84, 78, 91, 72, 82, 89, 88, 85, 78, 73, 89, 85, 81, 89, 76, 82, 88, 89, 79, 88, 70, 87, 86, 88, 84, 76, 94, 90, 93, 77, 91, 84, 74, 80, 86, 87, 81.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes. The rich source comes after 20 minutes.

### T-maze, 1 drinking hole per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 3 drinking holes per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 52, 46, 46, 53, 53, 46, 53, 50, 45, 53, 49, 54.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 9 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 44, 58, 36, 64, 74, 40, 69, 61, 67, 63, 52, 57, 47, 57, 42, 44, 58, 53, 71, 53, 59, 62, 56, 64, 65, 71, 65, 39, 62, 64, 67, 70, 52, 72, 67, 50, 46, 68, 69, 72.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 27 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 35, 58, 35, 64, 71, 33, 65, 65, 69, 64, 47, 64, 47, 57, 42, 44, 58, 53, 75, 53, 62, 66, 55, 71, 66, 72, 57, 40, 61, 69, 75, 72, 52, 74, 59, 58, 58, 68, 72, 74.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### Equal branches, 3 and 10 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 95, 96, 95, 95, 92, 92, 92, 97, 97, 91, 95, 97.
- Assumptions: the size of the bridge, the number of ants and the duration are those of the study of 2004; the study of 2006 was only read through a review, that gives no number of runs. Agreeing means more than half of the traffic on the wide branch.

### T-maze, 1 hole, then 3 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 74, 75, 75, 75, 75, 75.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. Ants are counted over the last 50 minutes, as in the study.

### T-maze, 9 holes, then 27 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 75, 62, 70, 71, 76, 69, 73, 69, 86, 69, 64, 68, 69, 75, 67, 77, 76, 78, 61, 75, 72, 67, 75, 62.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. Ants are counted over the last 50 minutes, as in the study.
