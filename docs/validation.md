# Validation

Published experiments on *Lasius niger*, replayed by the simulation. Written by
`cargo run --release -p forage_bench -- --report docs/validation.md`: do not edit.

**5 of 7 published results are reproduced.**

| Experiment | Published | Simulated | Agrees |
|---|---|---|---|
| Bridge with two equal branches | [Most runs: over 2/3 of the traffic on one branch](https://arxiv.org/pdf/cond-mat/0403142) | 12 of 12 runs | yes |
| Bridge with two equal branches | [At most about 100 crossings per minute](https://arxiv.org/pdf/cond-mat/0403142) | 55 per minute | yes |
| Bridge with a short and a long branch | [A large majority on the short branch](https://agris.fao.org/search/en/records/65dfc4d40f3e94b9e5dc267e) | 12 of 12 runs | yes |
| Two identical sources | [Always one source, whichever it is](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 12 of 12 runs | yes |
| Rich and poor source | [Always the rich source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 7 of 12 runs | **no** |
| Poor source first, rich one later | [They stay on the poor source](https://www.wiko-berlin.de/fileadmin/Jahrbuchberichte/1993/1993_94_Deneubourg_Jean_Louis_et_al_Aufsatz_Jahrbuchbericht.pdf) | 12 of 12 runs | yes |
| T-maze with two identical feeders | [On average 63 % of the ants at the leading feeder](https://journals.plos.org/plosone/article?id=10.1371%2Fjournal.pone.0044501) | 80 % | **no** |

## Details

### Bridge with two equal branches

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 5, 88, 92, 92, 6, 18, 95, 22, 92, 77, 87, 96.
- Assumptions: branches of 21 cm at 30° from the axis, and the size of both ends (the text read gives no lengths). The rate is the top of the axis of a figure: 50 ants per minute on each branch.

### Bridge with a short and a long branch

- 12 runs of 60 minutes with 500 ants, counted from minute 0.
- Percentage on the first side, run by run: 98, 97, 99, 98, 97, 98, 96, 96, 98, 98, 98, 98.
- Assumptions: every length: only the abstract could be read. Branches of 21 and 43 cm, 10 mm wide, 500 ants, 60 minutes and the 2/3 limit are taken from the bridge with equal branches.

### Two identical sources

- 12 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 73, 94, 92, 89, 3, 8, 93, 11, 21, 8, 84, 13.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Rich and poor source

- 12 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 93, 95, 94, 93, 61, 42, 18, 89, 79, 6, 94, 8.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes.

### Poor source first, rich one later

- 12 runs of 60 minutes with 500 ants, counted from minute 40.
- Percentage on the first side, run by run: 95, 89, 97, 96, 89, 80, 88, 97, 92, 95, 92, 96.
- Assumptions: a passage 1 cm wide between the nest and the arena, which the text read does not describe (without it, no source is chosen); places in the 0.8 m² arena, 500 ants, and 'concentrate' taken as over 2/3 of the loads during the last 20 minutes. The rich source comes after 20 minutes.

### T-maze with two identical feeders

- 12 runs of 120 minutes with 2500 ants, counted from minute 0.
- Percentage on the first side, run by run: 20, 76, 80, 81, 84, 87, 78, 22, 23, 18, 77, 84.
- Assumptions: the published mean, 0.63 ± 0.06 with 27 drinking holes, is the share of the feeder that led after 5 minutes; here it is the share of the one that led at the end, which is a little higher. 2,500 workers (2,400 to 4,700 in the study), and the size of both ends.
