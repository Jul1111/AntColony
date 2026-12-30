# Changelog

Versions follow [semantic versioning](https://semver.org).

## Not released yet

- Fourteen published experiments to replay, with the ants counted beside the published result.
- A traffic map: where ants walked since the start (`G`).
- Three maps: a garden with four foods among stones, rooms with doors, and a wall with a short and
  a long way round.
- Ants taste food, and often refuse it when it is poorer than what the colony has in store. The rich
  source now wins about 9 runs in 10, instead of 6.
- Light palettes are no longer greyish: panels, disabled buttons and fades have their true color.
- Messages that are not errors no longer look like errors with red palettes.
- Previews of maps show walls as the map does.
- One button opens the panel, and its tabs choose the page.
- Maps are chosen in one place, with their previews. The panel tells whether the map has unsaved edits.
- Going back from the controls or the maps returns to the simulation when they were opened from it.
- "Revert map" no longer restarts a map without edits.
- The speed is always shown in the top bar, even when it is not one of the buttons.
- The tool bar stays in the middle of the map when the panel is open, and the panel keeps its height.
- Statistics take half the height, and leave room for the charts.

## 0.1.1 — 2026-12-28

- Ants no longer cross walls, nor stay inside one when the nest is moved.
- Closing the window asks what to do with unsaved edits, as "Quit" does.
- "Revert map" goes back to the last saved version of the map.
- A saved map is shown under its new name.
- Enter saves a map or a palette under the typed name.
- The tool bar, the messages and the card of the followed ant no longer hide the map or each other.
- A map too large to draw is refused with a message instead of stopping the application.
- A file that cannot be written completely keeps its former content.
- A mistake in the command line is reported.
- Painting walls is about twice as fast.

## 0.1.0 — 2026-12-27

First version.

### The simulation
- Ants of *Lasius niger* that search, drink, mark trails, remember their way, meet, push each
  other, get hungry, are born and die.
- Temperature, day and night, food of different sweetness.
- Fourteen experiments replayed and compared with published results.

### The application
- Maps to try, to draw and to save.
- One ant to follow, with a drawing of what it feels.
- Charts of the whole run, CSV export, pictures without the interface.
- Day and night themes, and a palette editor.
- Applications for macOS and Windows.
