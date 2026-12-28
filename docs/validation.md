# Validation

Published experiments on *Lasius niger*, replayed by the simulation. Written by
`cargo run --release -p forage_bench -- --report docs/validation.md`: do not edit.

**7 of 12 published results are reproduced.** Some parameters were
chosen with these experiments.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Equal branches, 6 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 10 of 12 runs | yes |
| Equal branches, 3 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| Bridge with two equal branches | [Most runs: over 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| Bridge with two equal branches | [At most about 100 crossings per minute](https://arxiv.org/pdf/cond-mat/0403142) | 31 per minute | yes |
| Bridge with a short and a long branch | [A large majority on the short branch](https://agris.fao.org/search/en/records/65dfc4d40f3e94b9e5dc267e) | 12 of 12 runs | yes |
| Two identical sources | [Always one source, whichever it is](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 39 of 40 runs | **no** |
| Rich and poor source | [Always the rich source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 35 of 40 runs | **no** |
| Poor source first, rich one later | [They stay on the poor source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 38 of 40 runs | **no** |
| T-maze, 1 drinking hole per feeder | [On average 51 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | yes |
| T-maze, 3 drinking holes per feeder | [On average 59 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | **no** |
| T-maze, 9 drinking holes per feeder | [On average 62 ± 5 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 55 % | **no** |
| T-maze, 27 drinking holes per feeder | [On average 63 ± 6 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 57 % | yes |

## Exam

**3 of 3 published results are predicted.** These experiments must
never be used to choose parameters.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Equal branches, 3 and 10 mm wide | [Ants choose the wider branch](https://journals.biologists.com/jeb/article/213/14/2357/9832/Ant-traffic-rules) | 12 of 12 runs | yes |
| T-maze, 1 hole, then 3 on the other side | [Most ants move to the new feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 24 of 24 runs | yes |
| T-maze, 9 holes, then 27 on the other side | [Most ants stay at the first feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 14 of 24 runs | yes |

## Details

### Equal branches, 6 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 60, 53, 54, 38, 72, 57, 49, 41, 43, 67, 42, 42.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Equal branches, 3 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 49, 44, 49, 58, 44, 59, 44, 53, 54, 50, 53, 49.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Bridge with two equal branches

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 23, 74, 82, 79, 76, 19, 29, 71, 20, 82, 82, 19.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths). The rate is the top of the axis of a figure: 50 ants per minute on each branch. It is a peak, not the mean counted here: 500 workers that get full with 1,000 loads cannot average more than 33 crossings per minute over an hour.

### Bridge with a short and a long branch

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 82, 86, 83, 87, 85, 83, 83, 83, 87, 79, 83, 81.
- Assumptions: every length: only the abstract could be read. Branches of 21 and 43 cm, 10 mm wide, 500 ants, 60 minutes and the 2/3 limit are taken from the bridge with equal branches.

### Two identical sources

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 27, 89, 31, 24, 13, 85, 81, 15, 83, 15, 14, 76, 23, 79, 90, 17, 78, 29, 16, 18, 19, 16, 54, 92, 75, 18, 20, 74, 16, 78, 85, 76, 78, 10, 79, 25, 20, 28, 17, 5.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Rich and poor source

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 97, 99, 88, 93, 32, 94, 100, 99, 96, 24, 97, 96, 46, 97, 99, 98, 98, 97, 97, 99, 94, 58, 93, 100, 96, 94, 92, 94, 87, 95, 86, 88, 92, 93, 95, 91, 34, 95, 99, 93.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Poor source first, rich one later

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 77, 91, 84, 88, 51, 76, 81, 84, 82, 78, 82, 88, 74, 74, 88, 83, 86, 70, 85, 86, 91, 76, 93, 90, 75, 79, 84, 85, 89, 80, 71, 82, 85, 74, 87, 76, 95, 79, 71, 60.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes. The rich source comes after 20 minutes.

### T-maze, 1 drinking hole per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 51, 51, 51, 50, 53, 48, 51, 49, 51, 51, 49, 51.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 3 drinking holes per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 52, 49, 53, 53, 48, 49, 50, 49, 48, 46, 49, 52.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 9 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 50, 48, 50, 52, 47, 58, 63, 59, 52, 50, 50, 68, 48, 52, 51, 51, 54, 60, 56, 64, 58, 58, 39, 51, 55, 62, 57, 47, 59, 52, 60, 64, 41, 61, 57, 59, 60, 53, 55, 60.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 27 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 66, 42, 61, 57, 63, 72, 65, 45, 56, 49, 50, 58, 41, 67, 58, 44, 64, 64, 47, 69, 54, 52, 44, 36, 64, 42, 66, 46, 56, 74, 63, 65, 42, 61, 57, 64, 62, 61, 72, 70.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### Equal branches, 3 and 10 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 93, 90, 91, 94, 89, 90, 88, 95, 87, 88, 93, 94.
- Assumptions: the size of the bridge, the number of ants and the duration are those of the study of 2004; the study of 2006 was only read through a review, that gives no number of runs. Agreeing means more than half of the traffic on the wide branch.

### T-maze, 1 hole, then 3 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 71, 71, 75, 74, 72, 74, 68, 72, 69, 71, 71, 74, 72, 71, 70, 72, 70, 69, 71, 73, 70, 74, 73, 74.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. Ants are counted over the last 50 minutes, as in the study.

### T-maze, 9 holes, then 27 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 49, 50, 42, 55, 64, 48, 54, 53, 51, 63, 49, 57, 58, 47, 57, 47, 62, 50, 45, 59, 53, 49, 47, 51.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. Ants are counted over the last 50 minutes, as in the study.
