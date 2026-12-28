# Validation

Published experiments on *Lasius niger*, replayed by the simulation. Written by
`cargo run --release -p forage_bench -- --report docs/validation.md`: do not edit.

**7 of 12 published results are reproduced.** Some parameters were
chosen with these experiments.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Equal branches, 6 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 11 of 12 runs | yes |
| Equal branches, 3 mm wide | [Most runs: at most 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| Bridge with two equal branches | [Most runs: over 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| Bridge with two equal branches | [At most about 100 crossings per minute](https://arxiv.org/pdf/cond-mat/0403142) | 33 per minute | yes |
| Bridge with a short and a long branch | [A large majority on the short branch](https://agris.fao.org/search/en/records/65dfc4d40f3e94b9e5dc267e) | 12 of 12 runs | yes |
| Two identical sources | [Always one source, whichever it is](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 39 of 40 runs | **no** |
| Rich and poor source | [Always the rich source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 36 of 40 runs | **no** |
| Poor source first, rich one later | [They stay on the poor source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 37 of 40 runs | **no** |
| T-maze, 1 drinking hole per feeder | [On average 51 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | yes |
| T-maze, 3 drinking holes per feeder | [On average 59 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 51 % | **no** |
| T-maze, 9 drinking holes per feeder | [On average 62 ± 5 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 53 % | **no** |
| T-maze, 27 drinking holes per feeder | [On average 63 ± 6 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 58 % | yes |

## Exam

**2 of 3 published results are predicted.** These experiments must
never be used to choose parameters.

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Equal branches, 3 and 10 mm wide | [Ants choose the wider branch](https://journals.biologists.com/jeb/article/213/14/2357/9832/Ant-traffic-rules) | 12 of 12 runs | yes |
| T-maze, 1 hole, then 3 on the other side | [Most ants move to the new feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 24 of 24 runs | yes |
| T-maze, 9 holes, then 27 on the other side | [Most ants stay at the first feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 7 of 24 runs | **no** |

## Details

### Equal branches, 6 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 64, 54, 56, 40, 67, 49, 50, 37, 41, 63, 44, 43.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Equal branches, 3 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 46, 44, 52, 58, 44, 57, 49, 49, 48, 47, 51, 51.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths).

### Bridge with two equal branches

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 24, 74, 76, 75, 77, 24, 27, 75, 23, 78, 79, 24.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths). The rate is the top of the axis of a figure: 50 ants per minute on each branch. It is a peak, not the mean counted here: 500 workers that get full with 1,000 loads cannot average more than 33 crossings per minute over an hour.

### Bridge with a short and a long branch

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 77, 84, 83, 84, 86, 83, 83, 82, 86, 76, 85, 77.
- Assumptions: every length: only the abstract could be read. Branches of 21 and 43 cm, 10 mm wide, 500 ants, 60 minutes and the 2/3 limit are taken from the bridge with equal branches.

### Two identical sources

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 29, 86, 22, 12, 16, 86, 70, 21, 74, 20, 20, 79, 23, 78, 87, 21, 78, 25, 14, 18, 24, 16, 20, 75, 82, 22, 17, 74, 22, 80, 92, 73, 66, 14, 72, 21, 16, 31, 30, 11.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Rich and poor source

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 91, 94, 89, 93, 30, 94, 96, 92, 93, 89, 93, 90, 55, 95, 99, 100, 95, 99, 96, 99, 96, 56, 93, 100, 99, 94, 90, 95, 95, 93, 95, 89, 95, 88, 96, 92, 42, 93, 99, 95.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Poor source first, rich one later

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 77, 84, 73, 83, 47, 82, 82, 82, 78, 83, 63, 81, 89, 70, 86, 77, 78, 69, 80, 80, 79, 87, 82, 83, 77, 81, 89, 77, 79, 56, 85, 85, 72, 84, 81, 90, 79, 77, 74, 78.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes. The rich source comes after 20 minutes.

### T-maze, 1 drinking hole per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 50, 49, 52, 52, 50, 52, 52, 48, 49, 51, 51, 50.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 3 drinking holes per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 53, 48, 50, 52, 55, 47, 48, 50, 52, 49, 51, 51.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 9 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 53, 49, 47, 54, 55, 54, 56, 52, 51, 50, 49, 54, 49, 57, 54, 52, 51, 56, 48, 57, 56, 50, 42, 55, 54, 53, 62, 49, 57, 56, 54, 59, 49, 53, 51, 56, 50, 56, 54, 56.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 27 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 65, 51, 67, 55, 67, 71, 66, 40, 53, 54, 53, 60, 46, 68, 57, 44, 59, 71, 53, 64, 50, 53, 36, 44, 64, 53, 60, 43, 60, 68, 65, 67, 41, 63, 58, 57, 62, 60, 72, 61.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### Equal branches, 3 and 10 mm wide

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 89, 92, 88, 87, 90, 90, 92, 92, 86, 91, 93, 88.
- Assumptions: the size of the bridge, the number of ants and the duration are those of the study of 2004; the study of 2006 was only read through a review, that gives no number of runs. Agreeing means more than half of the traffic on the wide branch.

### T-maze, 1 hole, then 3 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 70, 71, 74, 73, 71, 72, 69, 70, 73, 73, 74, 69, 75, 72, 74, 72, 71, 68, 72, 73, 68, 70, 71, 71.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. Ants are counted over the last 50 minutes, as in the study.

### T-maze, 9 holes, then 27 on the other side

- 24 runs of 95 minutes with 2500 ants, counted from minute 45.
- Percentage on the first side, run by run: 31, 47, 44, 58, 55, 54, 52, 41, 50, 47, 57, 41, 57, 45, 41, 44, 45, 41, 46, 41, 35, 43, 36, 48.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), of which 7 % bring food: with this share, as many ants drink as in figure 2B of the study. Ants are counted over the last 50 minutes, as in the study.
