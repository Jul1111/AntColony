# Validation

Published experiments on *Lasius niger*, replayed by the simulation. Written by
`cargo run --release -p forage_bench -- --report docs/validation.md`: do not edit.

**4 of 10 published results are reproduced.**

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Bridge with two equal branches | [Most runs: over 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 11 of 12 runs | yes |
| Bridge with two equal branches | [At most about 100 crossings per minute](https://arxiv.org/pdf/cond-mat/0403142) | 21 per minute | yes |
| Bridge with a short and a long branch | [A large majority on the short branch](https://agris.fao.org/search/en/records/65dfc4d40f3e94b9e5dc267e) | 12 of 12 runs | yes |
| Two identical sources | [Always one source, whichever it is](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 37 of 40 runs | **no** |
| Rich and poor source | [Always the rich source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 23 of 40 runs | **no** |
| Poor source first, rich one later | [They stay on the poor source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 37 of 40 runs | **no** |
| T-maze, 1 drinking hole per feeder | [On average 51 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 50 % | yes |
| T-maze, 3 drinking holes per feeder | [On average 59 ± 4 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 51 % | **no** |
| T-maze, 9 drinking holes per feeder | [On average 62 ± 5 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 72 % | **no** |
| T-maze, 27 drinking holes per feeder | [On average 63 ± 6 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 75 % | **no** |

## Details

### Bridge with two equal branches

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 96, 87, 5, 90, 8, 8, 53, 7, 9, 92, 91, 8.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths). The rate is the top of the axis of a figure: 50 ants per minute on each branch.

### Bridge with a short and a long branch

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 94, 95, 95, 97, 96, 97, 96, 95, 96, 96, 98, 95.
- Assumptions: every length: only the abstract could be read. Branches of 21 and 43 cm, 10 mm wide, 500 ants, 60 minutes and the 2/3 limit are taken from the bridge with equal branches.

### Two identical sources

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 93, 91, 94, 86, 94, 9, 59, 17, 92, 20, 87, 16, 2, 92, 14, 10, 89, 10, 19, 7, 15, 44, 71, 8, 70, 9, 14, 66, 88, 92, 93, 85, 84, 83, 95, 20, 10, 91, 1, 94.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Rich and poor source

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 86, 89, 94, 71, 87, 37, 20, 22, 5, 6, 94, 62, 32, 69, 12, 61, 93, 8, 6, 90, 95, 92, 92, 26, 66, 83, 90, 76, 97, 87, 88, 18, 90, 58, 88, 28, 82, 89, 5, 87.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Poor source first, rich one later

- 40 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 87, 86, 94, 89, 96, 93, 92, 91, 86, 87, 83, 92, 90, 93, 97, 94, 96, 77, 92, 90, 88, 71, 97, 53, 94, 84, 93, 95, 93, 84, 96, 90, 94, 95, 93, 25, 95, 85, 69, 16.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes. The rich source comes after 20 minutes.

### T-maze, 1 drinking hole per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 51, 50.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 3 drinking holes per feeder

- 12 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 58, 51, 50, 51, 49, 53, 49, 51, 50, 50, 52, 52.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 9 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 77, 80, 25, 67, 68, 80, 46, 77, 44, 79, 77, 43, 81, 78, 73, 85, 75, 80, 74, 78, 78, 77, 52, 80, 79, 74, 72, 84, 73, 80, 84, 83, 80, 55, 68, 77, 73, 83, 74, 70.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.

### T-maze, 27 drinking holes per feeder

- 40 runs of 125 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 79, 84, 20, 73, 68, 84, 46, 82, 44, 80, 83, 43, 88, 81, 83, 85, 81, 83, 80, 81, 77, 86, 52, 79, 81, 84, 70, 82, 87, 82, 84, 91, 85, 55, 68, 78, 74, 82, 75, 72.
- Assumptions: 2,500 workers (2,400 to 4,700 in the study), and the size of both ends. The feeder that leads is the one with more ants 5 minutes after the first drink, as in the study.
