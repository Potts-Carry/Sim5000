# Requirements

One row is one behaviour that can be tested. The program `rows` reads this file, `steps.md` (which step closes a row), `done.txt` (which steps are finished), `anchors.txt` (which places of the original a row may cite) and `reasons.tsv` (why a row is not `sourced`); `scripts/check-rows.sh` runs it.

- `id`: a group and a number, never used again for something else. SYS system, displays and controllers; PFD flight instruments; EIS engine indications; MAP the pane 'Navigation Map'.
- `source`: where the original says it, as `<document>#<anchor>`, several with a comma between. The document is the maker's number without the leading `190-`, with its revision in lower case. The anchor is a section (`s1-2-button-types`), a figure (`fig-1-7`) or a table (`tab-1-4`), the smallest that holds it. No page numbers. An anchor cited for the first time is added to `anchors.txt`.
- `requirement`: words in single quotes stand on the screen or on the face of a control. Where the original shows a name of a maker, a product or a unit, the row already has ours; `words.tsv` says which is which.
- `gear`: `std`, or `opt: <device>` for what exists only with that device.
- `basis`: `sourced` when the original says or shows it, `derived` when it follows from what it says, `assumed` when it was chosen. A row takes the weakest of its parts. Each row that is not `sourced` has its reason in `reasons.tsv`.
- `level`: `high`, `medium` or `low`. It decides how much evidence a row needs and is provisional; it is not a software level.

## What is here

The rows are written part by part. Here are the displays, the controllers, their controls, the softkeys with all their levels, the first screens and the panes: of chapter 1 of 02537-03a the two headings about the system and its controls, and of the third power-on with the alignment, the normal operation, the reversion, the failure of a touchscreen controller and the annunciations. Of the sixth part, the utilities, there is the timer. Of chapter 2 they are the flight instruments: attitude, airspeed with the speed bugs, altitude with its alerts, the altimeter setting, vertical speed, compass, turn rate, course deviation, bearing pointers, wind, temperature and minimums, the units of the other side, and what stands in place of a value that is missing.

The two tables of softkeys say which level a softkey stands on, and in which order, but not at which place below the screen. Pictures show places: of the two top levels, and figure 6-111 of one lower level, where the softkeys follow each other from the first place on and `Back` comes after them (SYS-305). The rows of the other levels give the order alone.

Some softkeys and choices are without the mark of an option although a device behind them is one. `Data Link Settings`, `Data Link`, `Weather Legend` and `METAR` serve every supplier of weather, each of which is a different option, and a row can name one device only. The names of the suppliers and `ADF` are choices of a softkey that is always there. For none of them does the original say that it is missing without its device.

The gyro mode of the heading (SYS-291 to 300) is an option in the original. This deck has it as standard, so these rows are `assumed`.

Not yet here from the same places:

- the units behind the displays: audio, radios, sensors, servos, radar, data links
- softkeys that only a later chapter names: two for the air data computers, and more for the radar
- the autopilot controller, which has a chapter of its own
- which values the attitude and heading unit still gives when one of its inputs fails, and the receivers for satellite navigation; what the flight display shows without a value is in PFD-136 to PFD-151 and PFD-155

Not yet here from chapter 2:

- vertical deviation, glideslope, glidepath and the marks for vertical navigation
- angle of attack, pitch limit, flight path marker, headings on the horizon and synthetic vision
- the altimeter setting for zero at the airport (QFE), the target for the engines on `Speed Bugs`, and the time of day in another form than `UTC`
- marker beacons, the warning for a low altitude, differences between two sensors (black on amber), the plate `VDI`, how these plates and those of PFD-140 flash when they are new, dead reckoning, and what an unusual attitude takes away and adds: the red chevrons, and the band of sky or ground at the edge of the screen, whose height no figure shows
- when the deviation scale of the flight plan changes between phases of flight and on an approach, and when the source changes by itself

The boxes in the pictures of the flight display that belong to radios, autopilot and flight plan come with those chapters. The pictures of chapter 2 show Full Mode. Split Mode is in figures 1-16 and 6-109, and no text says where its instruments are: PFD-132 to PFD-135 are measured there.

Of chapter 3 they are the strip of the engine indications (EIS-001 to EIS-030). The original has two forms of it, for engines with an electronic controller each and for engines with two of them. The figures of the strip show the first, and the rows follow that one.

Not yet here from chapter 3:

- the crew alerts, their keys and lamps, and the area below the strip where they stand
- the pane of a display in reversion, and the knobs that choose the reversion
- the tests of the systems, the page for the propulsion, and the values on `N1%` that only the second form of the strip has

Of chapter 5 they are the pane 'Navigation Map' without its ground: which way is up, the range ring, the aircraft and what stands there without a position, its ranges with the joystick, the choice of what is up, and one map for each controller in Half Mode (MAP-001 to MAP-017). With 'Full' a controller has the whole room for its map. The flight displays have no Split Mode yet, so a joystick that is moved aside has no other pane to lead to.

Not yet here from chapter 5:

- the ground, the flight plan and everything else that lies on the map, and the fields with the navigation data above it
- the settings of the map beside its orientation: its tabs, its detail and what the maps have in common; the range that the map chooses by itself, and north up above a range
- how far and for how long a position is reckoned, and the entry of one by hand

Of the other chapters only the places that the rows cite have been read: the page of figure 6-111, and in the third the display of the crew alerts and the reversion, and in the fourth the section about the transponder.

Where the original is not at one with itself, or leaves something open:

- `Timer`: the steps let the crew choose among several timers, and figure 1-31 shows the screen of one without a way to another. SYS-317 follows the figure; how a timer is chosen is open.
- `CAS Up` and `CAS Dn` on a flight display: table 1-1 has them on its first level. The third chapter says and shows that in reversion `CAS` leads to them; SYS-188 follows it. The picture of the first level in reversion, figure 1-23, is too coarse to read every label.
- `Split` in the button bar: figure 1-7 names it, table 1-4 does not, and nothing says what it does.
- `FPA`: the table of Split Mode has the choices `Auto`, `On` and `Off`, the table of Full Mode none, and chapter 2 has `Off`, `Manual` and `Auto` without naming a mode. SYS-303 takes those of chapter 2 for Full Mode, SYS-259 keeps those of the table for Split Mode.
- The level of the radar in Split Mode has seven softkeys (SYS-237), as many as there are places (SYS-016), yet every level below the top has `Back` (SYS-024). Where `Back` stands then is not said.
- `DG` has `Sync` in the table of Full Mode, `Slave` in that of Split Mode and in chapter 2. Chapter 2 also has other names for `HDG Sync` and `TRK Sync`. The rows follow the tables.
- The page of figure 6-111 calls the second choice of `Display` `Map`, the tables call it `Ground`, and it lists other choices for `WX Overlay`. The rows follow the tables.
- `HSI Track`: the steps in chapter 2 press a softkey of this name on the level of `Map Layout`. Neither table has it. SYS-306 adds it to that level, which Full Mode has; its place there and that it switches on and off are ours. Split Mode has no level of that name, and none of its rows has the softkey.
- `CRS` with the flight plan as source: the text has it in magenta, figure 2-38 in cyan. PFD-092 follows the text. `DTK` is magenta in the text and in the pictures except figure 2-57, where it is cyan; PFD-068 follows the text.
- Bearing on an instrument landing system: the text takes source and pointer away, figure 2-2 still has `ILS`, `NAV1` and the small pointer below the compass. PFD-104 speaks of the pointer on the compass alone.
- Bearing pointers: figure 2-31 also has the bearing in degrees beside the station. The text does not list it, and no row has it.
- Distance by radio: the text lists a tuning mode and the frequency before the distance; figure 2-2 has `DME1`, the distance, and the frequency with an `H` after it. PFD-119 takes the order from the figure.
- Wind: figure 2-43 has `KT` in one of the three forms, though all are in knots. The steps name the three softkeys by what they show, the tables `Option 1` to `Option 3` (SYS-218, SYS-231).
- Minimums: figure 2-55 is headed cyan within 2500 ft, the text has cyan from 100 ft up without an end (PFD-110). What takes a minimum away is said twice and not alike (PFD-115). The text sets it in a window for references, the steps and figure 2-56 on `Minimums`; the rows follow the steps.
- Free heading going back to the magnetometer: figure 2-64 has the figures in amber and an amber `HDG` beside them. The text says neither, and PFD-078 leaves both open.
- Highest airspeed that the pilot can set: 4 kt below VMO in chapter 2, VMO itself in table 7-4. PFD-026 follows chapter 2.
- Distance from the course: figure 2-32 has 1.25 NM beyond the second dot at `RNP 2.00`, where table 2-3 has that dot at 2.0 NM. PFD-094 follows the table.
- Figure 2-34 says that the second VOR is chosen and shows `LOC2`.
- Same source on both flight displays: chapter 2 turns its name amber, chapter 4 the deviation as well. PFD-096 takes both.
- Airport signs get their identifier at about 9 nautical miles in the tables of softkeys and at about 8 in chapter 2. SYS-255 follows the tables.
- Lower edge of Split Mode: figure 6-109 has `UTC` above `TMR`, no `ISA`, and `DIS` and `ETE` beside the compass; figure 1-16 has it as in Full Mode and the leg of the flight plan in a box below the altimeter. PFD-135 follows figure 1-16.
- Figure 6-109 has `CAS Up` and `CAS Dn`, subdued, at places 6 and 7 of the top level in Split Mode. Figure 1-5 has nothing there, and SYS-028 follows it.
- X in place of the heading: figure 2-29 has it in red, the first chapter calls it amber for a failed magnetometer. PFD-075 follows the picture.
- Heading without a valid value: the picture for the alignment has the ticks of the turn rate and an empty box, figures 2-27 and 2-29 have no ticks and either the track or an X in the box. PFD-147 leaves the ticks open.
- Two fields of `Avionics Settings` have other names in the steps than in the pictures: PFD-011 and PFD-072 follow figures 2-10 and 2-26.
- Airspeed has no minor ticks, neither in the text nor in the pictures. That the labels of the vertical speed have long ticks, and that zero has none, is seen in the pictures alone (figure 2-14).
- Left fuel flow: figure 3-2 has a `PPH` before its figures. Figures 3-1 and 3-3 do not have it, and EIS-022 follows them.
- Missing speed of the core: the general words of chapter 3 have an amber X for every value, those on `N2%` four dashes. EIS-008 follows the latter.
- Pointers of `N1%`: in the figures the scale is not even. From 58 to 78 it has 2° for one per cent, from 78 to 92 more than 3°. EIS-009 follows the figures.

## Standard

### Displays and controllers

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-001 | 02537-03a#s1-1 | Three equal display units: the left flight display, the multi-function display in the centre and the right flight display. | std | sourced | high |
| SYS-002 | 02537-03a#s1-1 | The screen of a display unit is 14 inches wide-format and has 1920 x 1200 pixels. | std | sourced | high |
| SYS-003 | 02537-03a#s1-1 | Left display unit in normal operation: flight instruments; one pane may stand beside them. | std | sourced | high |
| SYS-004 | 02537-03a#s1-1 | Centre display unit in normal operation: engine indications with crew alerts; one or two panes stand beside them. | std | sourced | high |
| SYS-005 | 02537-03a#s1-1 | Right display unit in normal operation: flight instruments; one pane may stand beside them. | std | sourced | high |
| SYS-006 | 02537-03a#s1-1 | Two touchscreen controllers, one for each pilot. They control panes, flight management, data entry and communication. | std | sourced | high |
| SYS-007 | 02537-03a#s1-1 | A touchscreen controller exchanges data with the flight display of its side, the audio unit of its side and the multi-function display. | std | sourced | medium |
| SYS-008 | 02537-03a#s1-1, 02537-03a#s1-2-pfd-controllers | Two display controllers, one for each pilot, for the flight display and for radio tuning. | std | derived | high |
| SYS-009 | 02537-03a#s1-1 | A display controller is connected to the flight display of its side and to the multi-function display. | std | sourced | medium |
| SYS-010 | 02537-03a#s1-1, 02537-03a#fig-1-2 | The flight displays are linked to the autopilot controller, of which there is one. | std | sourced | high |
| SYS-011 | 02537-03a#fig-1-3, 02537-03a#s1-2-pfd-controls | A display unit has a row of 12 keys below its screen and no knob. | std | sourced | medium |
| SYS-012 | 02537-03a#fig-1-6 | Face of a display controller, upper row from the left: joystick 'RANGE', key 'CLR', knob 'PFD', direct-to key (a D with an arrow through it), key 'COM/NAV', knob 'BARO'. | std | sourced | medium |
| SYS-013 | 02537-03a#fig-1-6 | Face of a display controller, lower row from the left: keys 'ENT', 'FPL', 'PROC'. | std | sourced | medium |
| SYS-014 | 02537-03a#fig-1-7 | Below the glass of a touchscreen controller, from the left: joystick, middle knob, and a large and a small knob on one axis at the right. | std | sourced | medium |

### Softkeys of the flight displays

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-015 | 02537-03a#s1-2-pfd-controls | Softkey labels stand in one row at the bottom of both flight displays; the key of the display unit below a label presses it. | std | sourced | medium |
| SYS-016 | 02537-03a#s1-2-pfd-controls, 02537-03a#fig-1-4, 02537-03a#fig-1-5 | Full Mode has 12 places for softkeys and Split Mode has 7, all below the flight instruments; each mode has its own levels. | std | sourced | medium |
| SYS-017 | 02537-03a#s1-2-pfd-controls | Which labels stand there follows from the level that was opened last. | std | sourced | medium |
| SYS-018 | 02537-03a#s1-2-pfd-controls | A softkey that switches something has a bar on its label: green for on, grey for off. | std | sourced | medium |
| SYS-019 | 02537-03a#s1-2-pfd-controls, 02537-03a#fig-1-4 | A softkey that goes through several choices shows the present one on its label, in cyan below the name. | std | sourced | medium |
| SYS-020 | 02537-03a#s1-2-pfd-controls | The two softkeys for the map range act at once and keep their label. | std | derived | medium |
| SYS-021 | 02537-03a#s1-2-pfd-controls | A softkey that leads to further softkeys puts their labels in place of the present ones. | std | sourced | medium |
| SYS-022 | 02537-03a#s1-2-pfd-controls | 45 seconds without a press on a lower level bring back the level above it. | std | sourced | medium |
| SYS-023 | 02537-03a#s1-2-pfd-controls, 02537-03a#fig-1-4 | The label of a softkey without a function at present is subdued. | std | sourced | medium |
| SYS-024 | 02537-03a#s1-2-pfd-controls | Every level below the top has the softkey 'Back', which leads one level up. | std | sourced | medium |
| SYS-025 | 02537-03a#fig-1-4 | Full Mode, top level, places 1 to 9: 'Map Range -', 'Map Range +', 'PFD Map Settings', 'Traffic Map', 'PFD Settings', 'OBS', 'Active NAV', 'Sensors', 'WX Radar Controls'. Places 10 to 12 are empty. | std | sourced | medium |
| SYS-026 | 02537-03a#fig-1-4 | Full Mode, top level: 'Traffic Map' and 'OBS' have a bar for on and off. | std | sourced | low |
| SYS-027 | 02537-03a#fig-1-4, 02537-03a#tab-1-1 | 'Active NAV' shows the source of the course deviation below its name, 'FMS' or 'VOR1' among them. | std | sourced | medium |
| SYS-028 | 02537-03a#fig-1-5 | Split Mode, top level, places 1 to 5: 'Traffic', 'PFD Settings', 'OBS', 'Active NAV', 'PFD Map Settings'. Places 6 and 7 are empty. | std | sourced | medium |
| SYS-029 | 02537-03a#tab-1-1 | Full Mode: 'Map Range -' makes the range of the map on the flight display smaller, 'Map Range +' larger. | std | sourced | medium |
| SYS-030 | 02537-03a#tab-1-1 | Full Mode: 'PFD Map Settings', 'PFD Settings', 'Sensors' and 'WX Radar Controls' each open a level of their own. | std | sourced | medium |
| SYS-031 | 02537-03a#tab-1-1 | Full Mode: after 'Traffic Map' the flight display shows traffic where its map was. | std | sourced | medium |
| SYS-032 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'WX Radar Controls' can be used only while the compass shows its map. | std | sourced | medium |
| SYS-033 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'OBS' can be used only while the flight plan steers and has an active leg. | std | sourced | medium |
| SYS-034 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | Each press of 'Active NAV' takes the next source: flight plan, first and second navigation receiver, and round again. | std | sourced | medium |
| SYS-035 | 02537-03a#tab-1-3 | Split Mode: 'Traffic' puts the traffic map into the map pane. | std | sourced | medium |
| SYS-036 | 02537-03a#tab-1-3 | Split Mode: 'PFD Settings' and 'PFD Map Settings' each open a level of their own. | std | sourced | medium |
| SYS-037 | 02537-03a#tab-1-2, 02537-03a#fig-1-22 | The multi-function display has two softkeys below the crew alerts, 'CAS Up' and 'CAS Dn', which scroll the alerts. | std | sourced | medium |

### Display controllers

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-038 | 02537-03a#s1-2-pfd-controllers | The left display controller acts on the left flight display, the right one on the right flight display. | std | sourced | high |
| SYS-039 | 02537-03a#fig-1-6 | Display controller, joystick, turn: changes the range of the map on the flight display. | std | sourced | medium |
| SYS-040 | 02537-03a#fig-1-6 | Display controller, joystick, push: puts a pointer on the map; pushing the stick up, down or sideways then moves the pointer and the map with it. The face says 'PUSH PAN' below the stick. | std | sourced | medium |
| SYS-041 | 02537-03a#fig-1-6 | Display controller, key 'CLR': erases an entry, cancels it, or closes a menu. | std | sourced | medium |
| SYS-042 | 02537-03a#fig-1-6 | Display controller, knob 'PFD', push: switches the selection cursor on and off. The face says 'PUSH ENT' below the knob. | std | sourced | medium |
| SYS-043 | 02537-03a#fig-1-6 | Display controller, knob 'PFD' with the cursor in a field: the large knob moves from character to character, the small one changes the character. | std | sourced | medium |
| SYS-044 | 02537-03a#fig-1-6 | Display controller, knob 'PFD' with the cursor in a list: the large knob scrolls. A scroll bar shows that the list is longer than its box. | std | sourced | medium |
| SYS-045 | 02537-03a#fig-1-6 | Display controller, direct-to key: starts a direct course. The pilot gives the identifier of the destination or picks it from the active flight plan. | std | sourced | medium |
| SYS-046 | 02537-03a#fig-1-6 | Display controller, key 'COM/NAV': switches radio tuning with this controller on and off. | std | sourced | medium |
| SYS-047 | 02537-03a#fig-1-6 | Display controller, knob 'BARO', turn: altimeter setting. | std | sourced | high |
| SYS-048 | 02537-03a#s2-1-altimeter-setting, 02537-03a#fig-1-6 | Display controller, knob 'BARO', push: standard pressure, or the setting that was prepared while standard pressure was set. The face says 'PUSH STD' below the knob. | std | sourced | high |
| SYS-049 | 02537-03a#fig-1-6 | Display controller, key 'ENT': confirms a choice in a menu or an entry. | std | sourced | medium |
| SYS-050 | 02537-03a#fig-1-6 | Display controller, key 'FPL': shows the flight plan. | std | sourced | medium |
| SYS-051 | 02537-03a#fig-1-6 | Display controller, key 'PROC': leads to the departures, arrivals and approaches of the flight plan or of an airport that is chosen. | std | sourced | medium |
| SYS-301 | 02537-03a#fig-1-2 | A display controller acts on the instruments of the flight display of its side and on the pane beside them. | std | sourced | medium |

### Screen of the touchscreen controllers

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-052 | 02537-03a#fig-1-7 | A touchscreen controller divides its screen into five zones. The contents fill the middle. Above them are the title and, at the upper edge, the communication bar; below them are the button bar and, nearest to the knobs, the label bar. | std | sourced | medium |
| SYS-053 | 02537-03a#s1-2-touchscreen-controller | The glass needs no pressure and works with gloves. | std | sourced | low |
| SYS-054 | 02537-03a#s1-2-touchscreen-controller, 02537-03a#fig-1-7 | The title names the present screen; what stands on the screen changes with entries and with the state of the system. | std | sourced | medium |
| SYS-055 | 02537-03a#s1-2-touchscreen-controller | The first screen gives access to every function. Its title depends on the display under control: 'PFD Home' for a flight display, 'Home' for the multi-function display. | std | sourced | medium |
| SYS-056 | 02537-03a#s1-2-touchscreen-controller | The button 'Home' leads to the first screen from every other screen. | std | sourced | medium |
| SYS-057 | 02537-03a#s1-2-touchscreen-controller | 'Back' and 'Cancel' lead to the screen that was shown before. | std | sourced | medium |
| SYS-058 | 02537-03a#s1-2-touchscreen-controller | The communication bar is there on every screen and can always be used; a screen opened from it takes the place below it and is left like any other. | std | sourced | high |
| SYS-059 | 02537-03a#fig-1-7 | The communication bar has COM, NAV and intercom; it also has the transponder while the controller works on the multi-function display, and the traffic map while it works on a flight display. | std | sourced | medium |
| SYS-060 | 02537-03a#fig-1-8 | Communication bar, from the left: 'Audio & Radios' above 'Intercom', the active above the standby frequency of 'COM1', 'MIC' above 'MON', the same for 'COM2', and the transponder with its mode above its code. | std | sourced | medium |
| SYS-061 | 02537-03a#fig-1-8 | Communication bar: 'Audio & Radios' and 'Intercom' open the screens of these names. | std | sourced | medium |
| SYS-062 | 02537-03a#fig-1-8 | Communication bar: a touch on a standby frequency opens the screen that tunes this radio. | std | sourced | medium |
| SYS-063 | 02537-03a#s1-2-touchscreen-controller | The button bar holds the buttons that fit the present screen. | std | sourced | medium |
| SYS-064 | 02537-03a#s1-2-touchscreen-controller | Contents longer than the screen bring 'Up' and 'Down' into the button bar. | std | sourced | medium |
| SYS-065 | 02537-03a#s1-2-touchscreen-controller | 'MSG' appears in the button bar when the system has a message. | std | sourced | high |
| SYS-066 | 02537-03a#tab-1-4 | 'MSG' opens the tab 'System Messages' of the screen 'Notifications' and flashes when a message is new. | std | sourced | high |
| SYS-067 | 02537-03a#tab-1-4 | 'Next' leads to the next task of the initialization. | std | sourced | medium |
| SYS-068 | 02537-03a#tab-1-4 | 'INIT' completes the initialization once its tasks are done. | std | sourced | medium |
| SYS-069 | 02537-03a#tab-1-4 | 'CPDLC' opens 'CPDLC Messages' and flashes when a message is new. | std | assumed | medium |
| SYS-070 | 02537-03a#tab-1-4 | 'Full' brings the multi-function display into Full Mode, 'Half' into Half Mode. | std | sourced | medium |
| SYS-071 | 02537-03a#tab-1-4 | 'Up' and 'Down' scroll a list. | std | sourced | medium |
| SYS-072 | 02537-03a#tab-1-4 | 'Cancel' gives up an entry and leads back; 'Enter' takes it over. | std | sourced | medium |
| SYS-073 | 02537-03a#fig-1-10 | Joystick, middle knob and right knobs each have a field of the label bar, which names the present function of that control. | std | sourced | medium |
| SYS-074 | 02537-03a#s1-2-touchscreen-controller | The label bar also shows that a knob cannot be used because a unit has failed. | std | sourced | high |
| SYS-302 | 02537-03a#fig-1-7 | The button bar can have 'Split' beside 'Full' and 'Half'. | std | sourced | low |

### Touching

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-075 | 02537-03a#s1-2-touchscreen-controller | A button has a cyan background as long as the finger is on it. | std | sourced | medium |
| SYS-076 | 02537-03a#s1-2-touchscreen-controller | A button acts when the finger leaves the glass inside its edge. | std | sourced | medium |
| SYS-077 | 02537-03a#s1-2-touchscreen-controller | A button does nothing when the finger leaves the glass outside its edge. | std | sourced | medium |
| SYS-078 | 02537-03a#s1-2-touchscreen-controller | Touchscreen controller: a click when a button is touched, and another sound when a touch is not accepted. The crew can have each of them or not. | std | sourced | low |
| SYS-079 | 02537-03a#s1-2-touchscreen-controller | A slider begins with a touch inside its box and follows the finger, also outside of it, until the finger leaves the glass or the end is reached. | std | sourced | medium |
| SYS-080 | 02537-03a#fig-1-11 | The slider of the volume lies and shows a percentage; the one of the map detail stands between 'Most' and 'Least', with a button for one step at each end. | std | sourced | low |
| SYS-081 | 02537-03a#s1-2-touchscreen-controller | What is longer than the screen has a scroll bar and follows a finger that is drawn up or down; a quick movement scrolls faster. | std | sourced | medium |
| SYS-082 | 02537-03a#s1-2-touchscreen-controller | A press on 'Up' or 'Down' scrolls by one page, a held press scrolls on. | std | sourced | medium |
| SYS-083 | 02537-03a#s1-2-touchscreen-controller, 02537-03a#fig-1-12 | Tabs stand at the side of their contents; a touch on one shows what belongs to it, and it is highlighted. | std | derived | medium |
| SYS-084 | 02537-03a#fig-1-12 | A setting that the crew can change has a button; one that is only for information has none. | std | sourced | medium |
| SYS-085 | 02537-03a#s1-2-touchscreen-controller, 02537-03a#fig-1-13 | A button or slider without a function at present is subdued. | std | sourced | medium |
| SYS-086 | 02537-03a#s1-2-touchscreen-controller | Values that the crew can change are as a rule cyan. | std | sourced | medium |
| SYS-087 | 02537-03a#s1-2-button-types, 02537-03a#fig-1-14 | A button that switches something has a bar: green for on, subdued for off. Each touch changes it. | std | sourced | medium |
| SYS-088 | 02537-03a#s1-2-button-types, 02537-03a#fig-1-15 | A button that holds a value opens a small window with buttons for the choice, or a keypad. | std | sourced | medium |
| SYS-089 | 02537-03a#s1-2-button-types | An amber X lies over a button whose function has failed, and the button does not react. | std | sourced | high |

### Joystick and knobs of the touchscreen controllers

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-090 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, joystick, turn: range of the map, or detail on some displays. | std | sourced | medium |
| SYS-091 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, joystick, push: map pointer on; push again: off. | std | sourced | medium |
| SYS-092 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, joystick, push while the pane of the weather radar is active: the controls of the radar come up; push again: they go. | std | sourced | medium |
| SYS-093 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, middle knob, turn: volume of the audio source that is selected. | std | sourced | medium |
| SYS-094 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, middle knob, push with a COM radio selected: squelch on and off. | std | sourced | medium |
| SYS-095 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, middle knob, push with a NAV radio selected on 'Audio & Radios': its identification can be heard. | std | sourced | medium |
| SYS-096 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, right knobs, tuning: the large one changes the frequency by 1 MHz, the small one by 1 kHz a step. | std | sourced | high |
| SYS-097 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, small right knob, short push: the other COM radio is tuned. | std | sourced | medium |
| SYS-098 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, small right knob, held for 1.5 seconds: the standby COM frequency becomes the active one. | std | sourced | high |
| SYS-099 | 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | Touchscreen controller, right knobs, data entry: the large one moves the cursor, the small one changes the character, a push of the small one enters the data. | std | sourced | medium |

### First screen

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-100 | 02537-03a#s1-2-home-screen | What a screen of a touchscreen controller holds depends on the options that are fitted. | std | sourced | low |
| SYS-101 | 02537-03a#s1-2-home-screen, 02537-03a#fig-1-7 | The first screen has 16 buttons in four rows of four: 'Map', 'Traffic', 'Weather', 'TAWS'; 'Direct To', 'Flight Plan', 'PROC', 'Charts'; 'Aircraft Systems', 'Checklist', 'Services', 'Utilities'; 'ATC Datalink', 'PERF', 'Waypoint Info', 'Nearest'. | std | assumed | medium |
| SYS-102 | 02537-03a#s1-2-home-screen | 'Map' brings up the pane 'Navigation Map'. While that pane is shown the button reads 'Map Selection' and leads to the screen of that name. | std | sourced | medium |
| SYS-103 | 02537-03a#s1-2-home-screen | 'Traffic' brings up the pane 'Traffic Map'. While that pane is shown the button reads 'Traffic Settings' and leads to the screen of that name. | std | sourced | medium |
| SYS-104 | 02537-03a#s1-2-home-screen | 'Weather' brings up a weather pane. While that pane is shown the button reads 'Weather Selection' and leads to the screen of that name. | std | sourced | medium |
| SYS-105 | 02537-03a#s1-2-home-screen | 'TAWS' brings up the pane 'TAWS'. While that pane is shown the button reads 'TAWS Settings' and leads to the screen of that name. | std | sourced | medium |
| SYS-106 | 02537-03a#s1-2-home-screen | 'Direct To' opens the screen 'Direct To'. | std | sourced | medium |
| SYS-107 | 02537-03a#s1-2-home-screen | 'Flight Plan' opens the screen 'Active Flight Plan' and shows a flight plan in the selected pane. | std | sourced | medium |
| SYS-108 | 02537-03a#s1-2-home-screen | 'PROC' opens the screen 'Procedures'; choosing a procedure may bring up a map. | std | sourced | medium |
| SYS-109 | 02537-03a#s1-2-home-screen | 'Charts' opens the screen 'Charts' and shows the chart in the selected pane. | std | sourced | medium |
| SYS-110 | 02537-03a#s1-2-home-screen | 'Aircraft Systems' opens the screen 'Aircraft Systems'. | std | sourced | medium |
| SYS-111 | 02537-03a#s1-2-home-screen | 'Checklist' shows the checklists in the selected pane. | std | sourced | medium |
| SYS-112 | 02537-03a#s1-2-home-screen | 'Services' opens the screen 'Services'. | std | sourced | medium |
| SYS-113 | 02537-03a#s1-2-home-screen | 'Utilities' opens the screen 'Utilities'. | std | sourced | medium |
| SYS-114 | 02537-03a#s1-2-home-screen | 'ATC Datalink' opens the screen 'ATC Datalink'. | std | assumed | medium |
| SYS-115 | 02537-03a#s1-2-home-screen, 02537-03a#s1-2-perf-performance-screen | 'PERF' opens the screen 'PERF'. | std | sourced | medium |
| SYS-116 | 02537-03a#s1-2-home-screen, 02537-03a#s1-2-waypoint-info-screen | 'Waypoint Info' opens the screen 'Waypoint Info'. | std | sourced | medium |
| SYS-117 | 02537-03a#s1-2-home-screen, 02537-03a#s1-2-nearest-screen | 'Nearest' opens the screen 'Nearest'. | std | sourced | medium |

### Screens that lead further

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-118 | 02537-03a#s1-2-map-selection-screen | 'Map Selection', two rows of two: 'Map', 'VFR'; 'IFR Low', 'IFR High'. | std | sourced | medium |
| SYS-119 | 02537-03a#s1-2-map-selection-screen | 'Map' on this screen shows the pane 'Navigation Map' and is then called 'Map Settings'. | std | sourced | medium |
| SYS-120 | 02537-03a#s1-2-weather-selection-screen | 'Weather Selection' has 'WX RADAR', which shows the pane 'Weather Radar'. | std | sourced | medium |
| SYS-121 | 02537-03a#s1-2-weather-selection-screen | A touch on a kind of weather shows its pane; the button then ends in 'Settings', and the next touch opens the settings of that weather. | std | sourced | medium |
| SYS-122 | 02537-03a#s1-2-aircraft-systems-screen | 'Aircraft Systems' has 'System Tests', which opens the screen 'System Tests', and 'Maintenance'. | std | sourced | medium |
| SYS-123 | 02537-03a#s1-2-aircraft-systems-screen | 'Maintenance' leads to functions for the maintenance staff, behind a password. | std | sourced | low |
| SYS-124 | 02537-03a#s1-2-utilities-screen | 'Utilities', four rows: 'Trip Planning'; 'Minimums', 'Trip Stats', 'Timer', 'Scheduled Messages'; 'GPS Status', 'Initialization', 'Documents'; 'Screen Cleaning', 'Crew Profile', 'Setup'. | std | sourced | medium |
| SYS-125 | 02537-03a#s1-2-utilities-screen | 'Trip Planning' opens the screen of that name and shows the pane of that name. | std | sourced | medium |
| SYS-126 | 02537-03a#s1-2-utilities-screen | 'Minimums' opens the screen of that name; the button itself shows the source, or 'Off', and the altitude. | std | sourced | medium |
| SYS-127 | 02537-03a#s1-2-utilities-screen | 'Trip Stats' opens the screen 'Trip Statistics'. | std | sourced | medium |
| SYS-128 | 02537-03a#s1-2-utilities-screen | 'Timer' opens the screen 'Timer', which works the timer of the flight display. | std | sourced | medium |
| SYS-129 | 02537-03a#s1-2-utilities-screen | 'Scheduled Messages' leads to messages that the crew writes for later; they appear among the notifications. | std | sourced | medium |
| SYS-130 | 02537-03a#s1-2-utilities-screen | 'GPS Status' shows a pane with the state of one receiver, 'GPS1 Status' or 'GPS2 Status'. | std | sourced | medium |
| SYS-131 | 02537-03a#s1-2-utilities-screen | 'Initialization' opens the screen 'Initialization'. | std | sourced | medium |
| SYS-132 | 02537-03a#s1-2-utilities-screen | 'Documents' has its controls on the controller and shows the document in the selected pane. | std | sourced | medium |
| SYS-133 | 02537-03a#s1-2-utilities-screen | After 'Screen Cleaning' the glass takes no touch until a knob of this controller is turned or pushed. | std | sourced | medium |
| SYS-134 | 02537-03a#s1-2-utilities-screen | 'Crew Profile' opens the screen 'Crew Profile'. | std | sourced | medium |
| SYS-135 | 02537-03a#s1-2-utilities-screen | 'Setup' opens the screen 'Setup'. | std | sourced | medium |
| SYS-136 | 02537-03a#s1-2-setup-screen | 'Setup', three rows of three with the last place empty: 'Avionics Settings', 'Avionics Status', 'Satellite Radio Info'; 'Gateway Registration', 'Wireless Setup', 'ATC Settings'; 'Database Status', 'ADS-B Status'. Buttons without their equipment are not there. | std | assumed | medium |
| SYS-137 | 02537-03a#s1-2-setup-screen | 'Avionics Settings' leads to time format, units, alerts, the fields of the data bar and audio. | std | sourced | medium |
| SYS-138 | 02537-03a#s1-2-setup-screen | 'Avionics Status' leads to the installed units, the airframe, software, databases and data links. | std | sourced | low |
| SYS-139 | 02537-03a#s1-2-setup-screen | 'Database Status' leads to the cycles of the databases. | std | sourced | medium |
| SYS-140 | 02537-03a#s1-2-perf-performance-screen | 'PERF', two rows of three below a box that names the data in use: 'Weight and Fuel', 'Takeoff Data', 'Active PERF'; 'Landing Data', 'Speed Bugs', 'Flap Speeds'. | std | assumed | medium |
| SYS-141 | 02537-03a#s1-2-waypoint-info-screen | 'Waypoint Info': 'Airport', 'INT', 'VOR'; 'NDB', 'VRP', 'User Waypoint'; 'Create Waypoint' alone in the middle of the last row. | std | sourced | medium |
| SYS-142 | 02537-03a#s1-2-nearest-screen | 'Nearest': 'Airport', 'INT', 'VOR'; 'NDB', 'VRP', 'User'; 'Airspace', 'ARTCC', 'FSS', 'Weather'. | std | sourced | medium |

### Timer

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-314 | 02537-03a#s1-6-timer | A timer counts up or down from the time that the crew gave it, in hours, minutes and seconds. | std | sourced | medium |
| SYS-315 | 02537-03a#s1-6-timer | A timer that has counted down to zero goes on from there and counts up. | std | sourced | medium |
| SYS-316 | 02537-03a#s1-6-timer | 'Reset' puts a timer that counts down back to the time it was given, and one that counts up to zero. | std | sourced | medium |
| SYS-317 | 02537-03a#fig-1-31 | 'Timer': at the top the button 'Time' with the time in cyan, below it 'Count' with 'Up' above 'Down', at its left 'Reset', at its right 'Start' or 'Stop'. The way in which the timer counts has the green bar. | std | sourced | medium |
| SYS-318 | 02537-03a#s1-6-timer | 'Start' starts the timer and then reads 'Stop', which stops it. | std | sourced | medium |
| SYS-319 | 02537-03a#s1-6-timer | 'Add Timer' brings timers of the crew's own beside that of the flight display. Such a timer can have a message for its end and goes with 'Delete'; that of the flight display has neither. | std | sourced | low |
| SYS-320 | 02537-03a#s1-6-timer | The time of a timer is given on a keypad or with the right knobs. | std | sourced | medium |
| SYS-321 | 02537-03a#s1-6-timer | Each flight display has a timer of its own, and the touchscreen controller of its side works it. | std | assumed | medium |
| SYS-322 | 02537-03a#s1-6-timer | 'Reset' stops a timer that runs. Choosing the other way to count changes neither the time nor whether the timer runs, and a countdown that is chosen so has that time as the one it was given. | std | assumed | low |
| SYS-333 | 02537-03a#s1-6-timer, 02537-03a#fig-4-122 | The keypad for the time of a timer has the digits 1 to 9 in rows of three, 0 below 8, and 'BKSP' at the right of the field. The digits come in from the right, and the place of the next one is lit. | std | derived | medium |
| SYS-334 | 02537-03a#s1-6-timer | A time with more than 59 minutes or seconds cannot be taken, and a seventh digit does nothing. A timer that is given a time stands until 'Start'. | std | assumed | low |
| SYS-336 | 02537-03a#fig-2-56 | 'Minimums' has the button of the source at the upper left with the source in cyan, and the keypad with the altitude in feet at its right. In the window the source in use is lit in blue. | std | derived | medium |
| SYS-337 | 02537-03a#s2-4-setting-the-minimum-altitude-alert-and-bug | An altitude above 16,000 ft cannot be taken. A source counts as soon as it is touched, and what has been entered stays meanwhile. While the source is 'Off', 'Utilities' has dashes for the altitude. | std | assumed | low |
| SYS-338 | 02537-03a#fig-2-5, 02537-03a#fig-2-6, 02537-03a#fig-2-7 | 'Speed Bugs' has the tabs at the left. Each speed has a button with a bar that is green while its bug is on, and beside it the value in knots, which leads to the keypad with the name of the speed. | std | derived | medium |
| SYS-339 | 02537-03a#s2-1-airspeed-indicator | 'Speed Bugs': a speed from 1 to 999 kt can be entered. The value for en route cannot be entered. 'N1%' is subdued, and so are 'All On' and 'All Off' where they would change nothing. While nothing tells whether the aircraft is in the air, it opens with 'Takeoff'. | std | assumed | low |
| SYS-340 | 02537-03a#s1-2-perf-performance-screen | While no performance data are in use, the box on 'PERF' has dashes for them. | std | assumed | low |

### Transponder

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-323 | 02537-03a#s4-4-transponder-controls, 02537-03a#fig-4-51 | In the communication bar a touch on the mode of the transponder opens 'Transponder', and one on its code opens 'Transponder 1' or 'Transponder 2', after the one in use. | std | sourced | medium |
| SYS-324 | 02537-03a#fig-4-53 | 'Transponder': at the left a frame 'XPDR/TCAS Mode' with 'Auto', 'TA Only', 'Altitude Reporting', 'On' and 'Standby' from above, the chosen one with the green bar; at the right 'Active' with the transponder in use, and 'Flight ID' below it. | std | sourced | medium |
| SYS-325 | 02537-03a#s4-4-transponder-mode-selection | With 'Altitude Reporting' the transponder answers with the altitude, with 'On' without it, and with 'Standby' not at all. Its code can be changed in each of them. | std | sourced | medium |
| SYS-326 | 02537-03a#tab-4-2 | For the transponder 'Auto' and 'TA Only' are the same as 'Altitude Reporting'; they differ in what the traffic system does. | std | sourced | medium |
| SYS-327 | 02537-03a#fig-4-60, 02537-03a#fig-4-61 | 'Transponder 1': a field with the present code, which is highlighted, 'Bksp' at its right, the digits 0 to 7 in two rows of four, and 'IDENT' and 'VFR' below them. 'Enter' stands at the right end of the button bar. | std | sourced | medium |
| SYS-328 | 02537-03a#s4-4-vfr-code | 'VFR' puts the code for flight under visual rules into the field, 1200 as delivered. It counts after 'Enter'. | std | sourced | medium |
| SYS-329 | 02537-03a#s4-4-ident-function, 02537-03a#fig-4-62 | 'IDENT' has the transponder identify, and does nothing in standby. While it identifies, 'IDENT' pulsates above the code in the communication bar. | std | sourced | medium |
| SYS-330 | 02537-03a#fig-4-60 | The first digit takes the place of the code in the field, and a fifth one does nothing. A code that is not whole cannot be taken. As soon as something is entered 'Back' reads 'Cancel'. After 'Enter' the screen is there from which the keypad was opened. | std | assumed | low |
| SYS-335 | 02537-03a#fig-4-60 | A whole code that is due to count by itself while the transponder tells nothing waits for 'Enter'. It does not count by itself when the transponder speaks again. | std | assumed | low |
| SYS-331 | 02537-03a#s4-4-flight-id-reporting | 'Flight ID' brings a keypad for the name of the flight, with at most eight characters. | std | sourced | medium |
| SYS-332 | 02537-03a#s4-4-transponder-selection, 02537-03a#fig-4-52 | 'Active' opens 'Select Active Transponder' with 'XPDR1' and 'XPDR2'; the one in use is highlighted. | std | sourced | medium |

### Who controls which pane

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-143 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes | Moving the joystick of a touchscreen controller to the left or right moves its selector to the next pane on that side. | std | sourced | high |
| SYS-144 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes | The pane under control has a coloured border, the selector. Its colour names the controller: cyan is left, dark purple is right. | std | sourced | high |
| SYS-145 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes, 02537-03a#fig-1-16 | Normal operation with the multi-function display in Half Mode: each controller has the two panes of its side, one on the multi-function display and one on the flight display in Split Mode. | std | sourced | high |
| SYS-146 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes | Either controller can take the one pane of Full Mode on the multi-function display, but never both at the same time. | std | sourced | high |
| SYS-147 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes | A button that belongs to a pane shows it where the selector is. | std | sourced | medium |
| SYS-148 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes | Each place for a pane remembers one designated pane. After another pane that cannot be designated, the place shows the designated one again. | std | sourced | medium |
| SYS-149 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes | On the first screen the button of the designated pane at the selector has a cyan border. | std | sourced | medium |
| SYS-150 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes | A pane that can be designated becomes the designated one of its place when it is chosen, and the cyan border goes to its button. | std | sourced | medium |
| SYS-151 | 02537-03a#s1-2-controlling-pfd-and-mfd-panes | These can be designated: navigation map, traffic, weather, 'TAWS', charts, checklist, documents. | std | sourced | medium |
| SYS-152 | 02537-03a#s1-2-mfd-full-and-half-modes | Full Mode of the multi-function display has one large pane, Half Mode has two side by side. The engine indications are the same in both. | std | sourced | high |
| SYS-153 | 02537-03a#s1-2-mfd-full-and-half-modes | Full Mode is there only for panes that have a large form. | std | sourced | medium |
| SYS-154 | 02537-03a#s1-2-mfd-full-and-half-modes | Power on the ground brings the multi-function display up in Half Mode, each controller at its own pane. | std | sourced | high |
| SYS-155 | 02537-03a#s1-2-mfd-full-and-half-modes, 02537-03a#fig-1-17 | Half Mode: selecting a pane that can also be shown in Full Mode brings the button 'Full' into the button bar. | std | sourced | medium |
| SYS-156 | 02537-03a#s1-2-mfd-full-and-half-modes, 02537-03a#fig-1-18 | 'Half' is in the button bar during Full Mode, also on the other controller when its selector is on the multi-function display. | std | sourced | medium |
| SYS-157 | 02537-03a#s1-2-mfd-full-and-half-modes | The controller that switched to Full Mode has the pane and its settings. | std | sourced | high |
| SYS-158 | 02537-03a#s1-2-mfd-full-and-half-modes | The other controller cannot work on the pane of Full Mode but can go back to Half Mode. | std | sourced | high |
| SYS-159 | 02537-03a#fig-1-18 | The other controller says 'Cross Side TSC in Full Screen Mode' over its subdued screen when it tries to work on the pane of Full Mode. | std | sourced | medium |
| SYS-160 | 02537-03a#s1-2-mfd-full-and-half-modes | Full Mode stays while the controller that switched to it chooses other panes that have a large form. | std | sourced | medium |
| SYS-161 | 02537-03a#s1-2-mfd-full-and-half-modes | Full Mode ends when the controller that switched to it chooses a pane without a large form. | std | sourced | medium |
| SYS-162 | 02537-03a#s1-2-mfd-full-and-half-modes | Full Mode ends when the other controller, with 'Half' in its button bar, touches it or any button that belongs to a pane. Its selector can then be seen again. | std | sourced | medium |
| SYS-163 | 02537-03a#s1-2-mfd-full-and-half-modes | Moving the joystick of the other controller towards the multi-function display brings 'Half' into its button bar. | std | sourced | medium |
| SYS-164 | 02537-03a#s1-2-mfd-full-and-half-modes | Neither Full Mode nor Half Mode exists while the multi-function display is in reversion. | std | sourced | high |
| SYS-344 | 02537-03a#fig-1-17, 02537-03a#fig-1-18 | 'Full' and 'Half' have one place in the button bar, the one after 'MSG', on every screen of a controller. The screen stays when one of them is touched. | std | assumed | medium |

### Entering data

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-165 | 02537-03a#s1-2-data-entry | Letters and digits are entered with the keypad on the glass or with the right knobs. | std | sourced | medium |
| SYS-166 | 02537-03a#s1-2-data-entry, 02537-03a#fig-1-20 | While an identifier is entered the system proposes one that fits, with name and symbol; what it adds is darker than what was entered. 'Enter' takes the proposal. | std | sourced | medium |
| SYS-167 | 02537-03a#s1-2-data-entry | 'Find' in an entry of a waypoint offers the recent, the nearest and the favourite waypoints and, when there is one, those of the active flight plan. | std | sourced | medium |
| SYS-168 | 02537-03a#s1-2-data-entry | 'Find' can also search by the name of a facility and by city. | std | sourced | medium |
| SYS-169 | 02537-03a#s1-2-data-entry | Choosing a waypoint fills in identifier, facility and city. | std | sourced | medium |
| SYS-170 | 02537-03a#s1-2-using-the-touchscreen-controller-keyboard-to-enter | A touch on a button with a value brings the keypad and highlights the button in cyan. | std | sourced | medium |
| SYS-171 | 02537-03a#s1-2-using-the-touchscreen-controller-keyboard-to-enter, 02537-03a#fig-1-20 | '123...' changes from letters to digits, 'ABC...' back to letters. | std | sourced | medium |
| SYS-172 | 02537-03a#s1-2-using-the-touchscreen-controller-keyboard-to-enter | 'Enter' takes the entry; 'Back', 'Cancel' and 'Home' leave the field as it was. | std | sourced | medium |
| SYS-173 | 02537-03a#fig-1-19 | Keypad of the flight plan on the whole screen: digits, letters, '/', '.', 'Find', 'Route', a key for degrees true, and 'BKSP'; the place where the entry goes is written below the field. | std | sourced | medium |
| SYS-174 | 02537-03a#fig-1-20 | Keypad with letters: 'A', 'B', 'Find', '123...', 'Backspace' in the first row, then 'C' to 'Z', six in a row. | std | sourced | medium |
| SYS-175 | 02537-03a#fig-1-20 | Keypad with digits: 'Find', 'ABC...', 'Backspace' in the first row, 'N', 'S', 'E', 'W' in a column at the left, 1 to 9 in rows of three, 0 below 8, and 'SPC'. | std | sourced | medium |
| SYS-176 | 02537-03a#s1-2-using-the-touchscreen-controller-keyboard-to-enter | A field that always takes the same number of characters needs no 'Enter': a transponder code counts 1.5 seconds after its fourth digit, unless it is cancelled before. | std | sourced | high |
| SYS-177 | 02537-03a#s1-2-using-the-touchscreen-controllers-large-and-small-right-knob | The small right knob turned to the right begins at K and goes on to Z and then from 0 to 9; to the left it goes the other way. Both ways go round. | std | sourced | medium |
| SYS-178 | 02537-03a#s1-2-using-the-touchscreen-controllers-large-and-small-right-knob | The large right knob goes to the next place of the entry or back to an earlier one. | std | sourced | medium |
| SYS-179 | 02537-03a#s1-2-using-the-touchscreen-controllers-large-and-small-right-knob, 02537-03a#s1-2-touchscreen-controller-joystick-and-knobs | A push of the small right knob takes the entry; 'Back' and 'Home' leave the field as it was. | std | sourced | medium |
| SYS-341 | 02537-03a#s1-2-using-the-touchscreen-controllers-large-and-small-right-knob | Right knobs in a field for digits: the small one goes round the digits that the field takes, and an empty place begins with 0 to the right and with the last digit to the left; in a time every place begins as 0. The place that it changes is lit. The large one goes no further than the first empty place. What the knobs have entered waits for the push or for 'Enter', a whole code too. | std | assumed | low |
| SYS-342 | 02537-03a#s4-4-entering-a-transponder-code | The first click of the large right knob, either way, brings the cursor to the first digit of the code that is there. The other fields for digits do the same. | std | derived | medium |

### Modes of the displays

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-180 | 02537-03a#s1-3-normal-operation | Full Mode of a flight display: the instruments and their softkeys have the whole screen. | std | sourced | high |
| SYS-181 | 02537-03a#s1-3-normal-operation, 02537-03a#fig-1-16 | Split Mode of a flight display: the part with the instruments is narrower and one pane stands on the outer side, at the left on the left display and at the right on the right one. | std | sourced | high |
| SYS-182 | 02537-03a#s1-3-normal-operation | The pedestal has a display format knob for each flight display, which switches it between Full Mode and Split Mode. | std | sourced | high |
| SYS-183 | 02537-03a#s1-3-normal-operation | The engine indications are at the left of the multi-function display, the panes at the right of them. | std | sourced | high |
| SYS-184 | 02537-03a#s1-3-normal-operation | Full Mode and Half Mode of the multi-function display are chosen on either touchscreen controller. | std | sourced | medium |
| SYS-185 | 02537-03a#s1-3-reversionary-display-operation | The pilot puts a display into reversion by turning the display format knob that belongs to it. The knobs are on the pedestal. | std | sourced | high |
| SYS-186 | 02537-03a#s1-3-reversionary-display-operation, 02537-03a#s3-5-reversionary-mode, 02537-03a#fig-3-12 | A display in reversion shows the flight instruments, condensed engine indications with crew alerts, and one pane. | std | sourced | high |
| SYS-187 | 02537-03a#fig-3-12, 02537-03a#fig-1-23 | Display in reversion: the instruments are at the right, the engine indications with the crew alerts at the upper left and the pane below them. | std | derived | medium |
| SYS-188 | 02537-03a#s3-4-cas-display, 02537-03a#fig-3-10, 02537-03a#fig-3-12 | Display in reversion: the softkey 'CAS' opens a level with 'CAS Up', 'CAS Dn' and 'Back'. | std | sourced | medium |
| SYS-189 | 02537-03a#s1-3-reversionary-display-operation, 02537-03a#fig-1-23 | One flight display failed, multi-function display in reversion: its pane belongs to the touchscreen controller on the side of the failure. | std | sourced | high |
| SYS-190 | 02537-03a#s1-3-reversionary-display-operation | Flight display in reversion: the touchscreen controller of its side has its pane. | std | sourced | high |
| SYS-191 | 02537-03a#s1-3-reversionary-display-operation | Both flight displays failed: the left touchscreen controller has the pane of the multi-function display; the right one keeps everything except the control of panes. | std | sourced | high |
| SYS-192 | 02537-03a#s1-3-reversionary-display-operation | The crew gets an alert when units exchange data on a backup path. | std | sourced | medium |
| SYS-193 | 02537-03a#s1-3-touchscreen-controller-failure | When one touchscreen controller is lost, the remaining one takes over every pane on every display, and serves both pilots for audio and radios. | std | sourced | high |

### Levels of softkeys, Full Mode

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-210 | 02537-03a#tab-1-1 | Full Mode, level of 'PFD Map Settings': 'Map Layout', 'Detail', 'Weather Legend', 'Traffic', 'Terrain', 'Data Link Settings', 'WX Overlay', 'METAR'. | std | sourced | medium |
| SYS-211 | 02537-03a#tab-1-1 | Full Mode, level of 'Map Layout': 'Map Off', 'Inset Map', 'HSI Map', 'Inset Traffic', 'HSI Traffic'. | std | sourced | medium |
| SYS-212 | 02537-03a#tab-1-1 | Full Mode, level of 'Data Link Settings': 'Data Link'. | std | sourced | medium |
| SYS-213 | 02537-03a#tab-1-1 | Full Mode, level of 'PFD Settings': 'Attitude Overlays', 'Bearing 1', 'Bearing 2', 'Other PFD Settings'. | std | sourced | medium |
| SYS-214 | 02537-03a#tab-1-1 | Full Mode, level of 'Attitude Overlays': 'Synthetic Terrain', 'Horizon Heading', 'Airport Signs', 'FPM Settings', 'SVS Traffic', 'FPA Ref Settings'. | std | sourced | medium |
| SYS-215 | 02537-03a#tab-1-1 | Full Mode, level of 'FPM Settings': 'FPM Enable'. | std | sourced | medium |
| SYS-216 | 02537-03a#tab-1-1 | Full Mode, level of 'FPA Ref Settings': '-1', '-0.1', 'FPA', '+0.1', '+1'. | std | sourced | medium |
| SYS-217 | 02537-03a#tab-1-1 | Full Mode, level of 'Other PFD Settings': 'Wind', 'AOA', 'Altitude Units'. | std | sourced | medium |
| SYS-218 | 02537-03a#tab-1-1 | Full Mode, level of 'Wind': 'Option 1', 'Option 2', 'Option 3', 'Off'. | std | sourced | medium |
| SYS-219 | 02537-03a#tab-1-1 | Full Mode, level of 'Altitude Units': 'Meters', 'IN', 'HPA'. | std | sourced | medium |
| SYS-220 | 02537-03a#tab-1-1 | Full Mode, level of 'Sensors': 'ATT/HDG Settings'. | std | sourced | medium |
| SYS-221 | 02537-03a#tab-1-1 | Full Mode, level of 'ATT/HDG Settings': 'ATT/HDG1', 'ATT/HDG2'. | std | sourced | medium |
| SYS-222 | 02537-03a#tab-1-1 | Full Mode, level of 'WX Radar Controls': 'Mode', 'Display', 'Tilt Down', 'Tilt Up', 'Gain -', 'Gain +', 'Features'. | std | sourced | medium |
| SYS-223 | 02537-03a#tab-1-1 | Full Mode, level of 'Features': 'Altitude COMP Tilt', 'Stabilizer'. | std | sourced | medium |
| SYS-224 | 02537-03a#tab-1-1, 02537-03a#s1-2-pfd-controls | Full Mode, softkeys for on and off: 'Weather Legend', 'Traffic', 'METAR', 'Synthetic Terrain', 'Horizon Heading', 'Airport Signs', 'FPM Enable', 'SVS Traffic', 'Meters', 'Altitude COMP Tilt', 'Stabilizer'. | std | derived | medium |
| SYS-291 | 02537-03a#tab-1-1, 02537-03a#s2-5-directional-gyro-dg-modes | Full Mode, level of 'Sensors', before 'ATT/HDG Settings': 'HDG Mode'. | std | assumed | medium |
| SYS-292 | 02537-03a#tab-1-1, 02537-03a#s2-5-directional-gyro-dg-modes | Full Mode, level of 'HDG Mode': 'DG', 'HDG-', 'HDG+', 'Sync To'. | std | assumed | medium |
| SYS-293 | 02537-03a#tab-1-1 | Full Mode, level of 'Sync To': 'HDG Sync', 'TRK Sync'. | std | assumed | medium |
| SYS-306 | 02537-03a#s2-1-manually-selecting-hsi-track | Full Mode, level of 'Map Layout', after 'HSI Traffic': 'HSI Track'. It switches the track for the compass on and off. | std | assumed | medium |

### Levels of softkeys, Split Mode

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-225 | 02537-03a#tab-1-3 | Split Mode, level of 'PFD Settings': 'Attitude Overlays', 'Bearing 1', 'Bearing 2', 'Other PFD Settings'. | std | sourced | medium |
| SYS-226 | 02537-03a#tab-1-3 | Split Mode, level of 'Attitude Overlays': 'SVS Settings', 'Synthetic Terrain', 'Horizon Heading', 'FPM Settings', 'FPA Ref Settings'. | std | sourced | medium |
| SYS-227 | 02537-03a#tab-1-3 | Split Mode, level of 'SVS Settings': 'Airport Signs', 'SVS Traffic'. | std | sourced | medium |
| SYS-228 | 02537-03a#tab-1-3 | Split Mode, level of 'FPM Settings': 'FPM Enable'. | std | sourced | medium |
| SYS-229 | 02537-03a#tab-1-3 | Split Mode, level of 'FPA Ref Settings': '-1', '-0.1', 'FPA', '+0.1', '+1'. | std | sourced | medium |
| SYS-230 | 02537-03a#tab-1-3 | Split Mode, level of 'Other PFD Settings': 'Wind', 'AOA', 'Altitude Units', 'Sensors'. | std | sourced | medium |
| SYS-231 | 02537-03a#tab-1-3 | Split Mode, level of 'Wind': 'Option 1', 'Option 2', 'Option 3', 'Off'. | std | sourced | medium |
| SYS-232 | 02537-03a#tab-1-3 | Split Mode, level of 'Altitude Units': 'Meters', 'IN', 'HPA'. | std | sourced | medium |
| SYS-233 | 02537-03a#tab-1-3 | Split Mode, level of 'Sensors': 'ATT/HDG Settings'. | std | sourced | medium |
| SYS-234 | 02537-03a#tab-1-3 | Split Mode, level of 'ATT/HDG Settings': 'ATT/HDG1', 'ATT/HDG2'. | std | sourced | medium |
| SYS-235 | 02537-03a#tab-1-3 | Split Mode, level of 'PFD Map Settings': 'HSI Map Layout', 'Map Range -', 'Map Range +', 'WX Radar Controls', 'Map Overlays'. | std | sourced | medium |
| SYS-236 | 02537-03a#tab-1-3 | Split Mode, level of 'HSI Map Layout': 'Map Off', 'HSI Map', 'HSI Traffic'. | std | sourced | medium |
| SYS-237 | 02537-03a#tab-1-3 | Split Mode, level of 'WX Radar Controls': 'Mode', 'Display', 'Tilt Down', 'Tilt Up', 'Gain -', 'Gain +', 'Features'. | std | sourced | medium |
| SYS-238 | 02537-03a#tab-1-3 | Split Mode, level of 'Features': 'Altitude COMP Tilt', 'Stabilizer'. | std | sourced | medium |
| SYS-239 | 02537-03a#tab-1-3 | Split Mode, level of 'Map Overlays': 'Terrain', 'Data Link Settings', 'WX Overlay', 'More'. | std | sourced | medium |
| SYS-240 | 02537-03a#tab-1-3 | Split Mode, level of 'Data Link Settings': 'Data Link'. | std | sourced | medium |
| SYS-241 | 02537-03a#tab-1-3 | Split Mode, level of 'More': 'METAR', 'Detail', 'Weather Legend', 'Traffic'. | std | sourced | medium |
| SYS-242 | 02537-03a#tab-1-3 | Split Mode: without the map in the compass, 'Map Range -', 'Map Range +' and 'Map Overlays' cannot be used. | std | sourced | medium |
| SYS-243 | 02537-03a#tab-1-3, 02537-03a#s1-2-pfd-controls | Split Mode, softkeys for on and off: 'Airport Signs', 'SVS Traffic', 'Synthetic Terrain', 'Horizon Heading', 'FPM Enable', 'Meters', 'Altitude COMP Tilt', 'Stabilizer', 'METAR', 'Weather Legend', 'Traffic'. | std | derived | medium |
| SYS-294 | 02537-03a#tab-1-3, 02537-03a#s2-5-directional-gyro-dg-modes | Split Mode, level of 'Sensors', before 'ATT/HDG Settings': 'HDG Mode'. | std | assumed | medium |
| SYS-295 | 02537-03a#tab-1-3, 02537-03a#s2-5-directional-gyro-dg-modes | Split Mode, level of 'HDG Mode': 'DG', 'HDG-', 'HDG+', 'Sync To'. | std | assumed | medium |
| SYS-296 | 02537-03a#tab-1-3 | Split Mode, level of 'Sync To': 'HDG Sync', 'TRK Sync'. | std | assumed | medium |

### What the softkeys of the lower levels do

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-244 | 02537-03a#fig-1-4 | The word below 'Active NAV', from one press to the next: 'FMS', 'VOR1', 'VOR2'. | std | sourced | medium |
| SYS-245 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | The map of a flight display lies in the compass after 'HSI Map' and is gone after 'Map Off'. Full Mode can also have it as an inset, after 'Inset Map'. | std | sourced | medium |
| SYS-246 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'HSI Traffic' puts traffic into the compass, 'Inset Traffic' into the inset. | std | sourced | medium |
| SYS-247 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Detail' clears the map step by step: 'All', 'DCLTR 1', 'DCLTR 2', 'Least'. | std | sourced | medium |
| SYS-248 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | What the steps of 'Detail' leave out: nothing at first, then the land, then special use airspace as well, and at last all but the active flight plan. | std | sourced | medium |
| SYS-249 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Weather Legend' adds a legend to the map: where the weather comes from, and a sign and the age for each product that is on. | std | sourced | medium |
| SYS-250 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Terrain' chooses how the map shows terrain: 'Off', 'Absolute', 'Relative'. | std | sourced | medium |
| SYS-251 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Data Link' chooses the supplier of the weather on the map: 'Satellite Radio', 'Gateway', 'ACARS'. | std | sourced | medium |
| SYS-252 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'WX Overlay' chooses the weather on the map: 'Off', 'WX Radar', 'ACARS'. | std | sourced | medium |
| SYS-253 | 02537-03a#tab-1-1 | Full Mode: the inset cannot show the picture of the airborne radar, only the map in the compass can. | std | sourced | medium |
| SYS-254 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Synthetic Terrain' draws the ground behind the attitude; 'Horizon Heading' writes headings along the line of zero pitch. | std | sourced | medium |
| SYS-255 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Airport Signs' marks airports nearer than about 15 nautical miles; from about 9 on, the mark has the identifier. | std | sourced | medium |
| SYS-256 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'SVS Traffic' shows traffic in the synthetic view, 'FPM Enable' the flight path marker on the attitude. | std | sourced | medium |
| SYS-257 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | '-1', '-0.1', '+0.1' and '+1' change the reference angle of the flight path by that many degrees. It ends at 9.9 up and down. | std | sourced | medium |
| SYS-258 | 02537-03a#tab-1-1, 02537-03a#tab-1-3, 02537-03a#s2-2-flight-path-angle-reference | 'FPA' has the reference angle on its label. The line for that angle is on the pitch scale, unless 'FPA' is at 'Off'. | std | sourced | medium |
| SYS-259 | 02537-03a#tab-1-3 | Split Mode, 'FPA' chooses when the reference line is there: 'Auto', 'On', 'Off'. | std | sourced | medium |
| SYS-260 | 02537-03a#tab-1-1 | Full Mode, 'Bearing 1' and 'Bearing 2', each for its own window: 'NAV1', 'NAV2', 'FMS', 'ADF', 'Off'. | std | derived | medium |
| SYS-261 | 02537-03a#tab-1-3 | Split Mode, 'Bearing 1' and 'Bearing 2', each for its own window: 'NAV1', 'NAV2', 'FMS', 'ADF1', 'ADF2', 'Off'. | std | derived | medium |
| SYS-262 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | A bearing window gives the waypoint and the satellite distance to it when the flight plan is its source, and the frequency when a direction finder is. | std | sourced | medium |
| SYS-263 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | Level of 'Wind': 'Option 1' gives the wind along and across the heading, 'Option 2' an arrow and the speed, 'Option 3' the direction in figures too. 'Off' takes the wind away. | std | sourced | medium |
| SYS-264 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'AOA' chooses when the angle of attack is shown: 'Auto', 'On', 'Off'. | std | sourced | medium |
| SYS-265 | 02537-03a#tab-1-1, 02537-03a#s2-1-altitude-display-units | 'Meters' adds boxes with the altitude and the selected altitude in metres; the scale stays in feet. 'IN' and 'HPA' choose the unit of the altimeter setting, inches of mercury or hectopascals. | std | sourced | medium |
| SYS-266 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'ATT/HDG1' and 'ATT/HDG2' choose by hand which of the two units gives attitude and heading. | std | sourced | high |
| SYS-267 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Mode' of the radar, silent or transmitting: 'Standby', 'On'. | std | sourced | medium |
| SYS-268 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Display' of the radar, looking for weather or at the ground: 'Weather', 'Ground'. | std | sourced | medium |
| SYS-269 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Tilt Down' and 'Tilt Up' move the antenna of the radar by a quarter of a degree for each press, and steadily while held. | std | sourced | medium |
| SYS-270 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | The gain of the radar goes down with 'Gain -' and up with 'Gain +': 0.5 for each press, steadily while held. '0.0' is the calibrated gain. | std | sourced | medium |
| SYS-271 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'Altitude COMP Tilt' lets the tilt of the antenna follow the altitude; 'Stabilizer' holds the antenna steady. | std | sourced | medium |
| SYS-303 | 02537-03a#s2-2-flight-path-angle-reference, 02537-03a#tab-1-1 | Full Mode, 'FPA' chooses when the reference line is there and who sets its angle: 'Off', 'Manual', 'Auto'. | std | derived | medium |
| SYS-304 | 02537-03a#s2-2-flight-path-angle-reference | Full Mode: a press on '-1', '-0.1', '+0.1' or '+1' brings 'FPA' to 'Manual'. | std | derived | medium |
| SYS-297 | 02537-03a#tab-1-1 | Full Mode, 'DG' chooses whether the heading follows the magnetometer: 'Sync', 'Free'. | std | assumed | high |
| SYS-298 | 02537-03a#tab-1-3 | Split Mode, 'DG' chooses whether the heading follows the magnetometer: 'Slave', 'Free'. | std | assumed | high |
| SYS-299 | 02537-03a#tab-1-1, 02537-03a#tab-1-3, 02537-03a#s2-5-directional-gyro-dg-modes | 'HDG-' turns the heading to the left and 'HDG+' to the right, but only while 'DG' is at 'Free'. | std | assumed | medium |
| SYS-300 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'HDG Sync' makes the heading equal to the selected one, 'TRK Sync' to the present track. | std | assumed | medium |

### Power-on and alignment

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-272 | 02537-03a#s1-3 | Display units and touchscreen controllers test themselves at power-on, and go on testing while they run. | std | sourced | medium |
| SYS-273 | 02537-03a#s1-3 | Test annunciations stand on the screens for a short time after power-on. As a rule the last is gone after a minute. | std | sourced | medium |
| SYS-274 | 02537-03a#s1-3 | At power-on the autopilot controller lights its lamps for a moment. | std | sourced | low |
| SYS-275 | 02537-03a#s1-3 | Both flight displays say 'AHRS ALIGN: Keep Wings Level' while the attitude and heading unit starts. | std | sourced | high |
| SYS-276 | 02537-03a#s1-3 | Attitude and heading are valid, as a rule, a minute after power-on at the latest. | std | sourced | medium |
| SYS-277 | 02537-03a#s1-3 | Alignment also succeeds while the aircraft taxies straight ahead, and in level flight. | std | sourced | medium |
| SYS-278 | 02537-03a#s1-3 | The pane 'Navigation Map' has the position of the aircraft as soon as the satellites are enough for one. | std | sourced | medium |
| SYS-279 | 02537-03a#s1-3-annunciations | As a rule a large 'X' lies over each field whose unit or function has failed. It is amber or red, depending on the unit. | std | sourced | high |
| SYS-280 | 02537-03a#s1-3-annunciations | Some instruments are still invalid after power-on, while their units start. Within a minute every field works. | std | sourced | medium |
| SYS-281 | 02537-03a#fig-1-26 | A flight display has 'MSG' in its upper left corner when the system has a message. | std | sourced | high |
| SYS-307 | 02537-03a#appendix-a-system-message-annunciations | A new system message flashes 'MSG' in the upper left corner of both flight displays and on the touchscreen controllers. Once the crew touches 'MSG' on either controller the sign on the flight displays is gone. | std | sourced | high |
| SYS-308 | 02537-03a#appendix-a-system-message-annunciations, 02537-03a#fig-a-3 | The tab 'System Messages' lists the messages, each with a title and a line below it. Those that still hold stand in a cyan box, the others without one, and the tab has the number of those that hold. | std | sourced | high |
| SYS-309 | 02537-03a#appendix-a-system-messages | 'ADC1 SERVICE' and 'ADC2 SERVICE': a failure of that air data unit has been found. | std | sourced | high |
| SYS-310 | 02537-03a#appendix-a-system-messages | 'AHRS1 GPS' and 'AHRS2 GPS': that attitude unit uses its second path to the satellites, does not have that path, or gets nothing of them. The line below the title says which. | std | sourced | high |
| SYS-311 | 02537-03a#appendix-a-system-messages | 'AHRS1 TAS' and 'AHRS2 TAS': that attitude unit gets no true airspeed from the air data unit. | std | sourced | high |
| SYS-312 | 02537-03a#appendix-a-system-message-annunciations | The newest message stands first. One that no longer holds stays in the list, and when it comes again it is new. | std | assumed | low |
| SYS-313 | 02537-03a#fig-1-26, 02537-03a#fig-3-12 | The sign on a flight display is a dark button with a black M in a bright blue field and 'MSG' in white below it. In reversion it stands in the corner of the part with the flight instruments. | std | derived | medium |

### Places of the flight instruments

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-001 | 02537-03a#fig-2-1 | Full Mode: airspeed is left of the centre, the altimeter right of it with the vertical speed at its right edge, the compass below the centre. The attitude fills the ground behind them. | std | sourced | medium |
| PFD-002 | 02537-03a#fig-2-1 | Full Mode, lower edge above the softkeys: at the left 'TAS' with 'GS' below it; at the right 'TMR' with 'UTC' below it, and 'ISA' left of 'UTC'. | std | sourced | medium |
| PFD-003 | 02537-03a#fig-2-1, 02537-03a#s2 | 'TAS' is the true airspeed and 'GS' the ground speed, both in knots ('226KT', '225KT'). | std | sourced | high |
| PFD-004 | 02537-03a#fig-2-1, 02537-03a#s2, 02537-03a#s2-5-unusual-attitudes | 'ISA' is the difference between the outside temperature and that of the standard atmosphere, in degrees Celsius with its sign ('+0°C'). | std | sourced | medium |
| PFD-154 | 02537-03a#fig-2-1 | 'UTC' and 'TMR' show hours, minutes and seconds with ':' between them ('14:21:51', '0:00:00'). The hours of 'TMR' have no zero before them, those of 'UTC' have two figures. | std | derived | medium |
| PFD-132 | 02537-03a#fig-6-109, 02537-03a#fig-1-16 | Split Mode: the pane has 39 % of the width of the display, the part with the flight instruments the rest. | std | derived | medium |
| PFD-133 | 02537-03a#s1-3-normal-operation, 02537-03a#fig-6-109, 02537-03a#fig-1-21 | Split Mode: the instruments have the size and the height above the lower edge that they have in Full Mode, and move sideways together. From airspeed to vertical speed they take 57 % of the width of the display, the compass 27 %. | std | derived | medium |
| PFD-134 | 02537-03a#fig-6-109, 02537-03a#fig-1-16 | Split Mode: attitude and compass have their middle at 46 % of the width of the part with the flight instruments, from its left edge. This holds for both flight displays: the right one is no mirror image of the left one. | std | derived | medium |
| PFD-135 | 02537-03a#fig-1-16, 02537-03a#fig-6-109 | Split Mode, lower edge above the softkeys: 'TAS' with 'GS' below it at the left, 'TMR' with 'UTC' below it at the right, and 'ISA' left of 'UTC', as in Full Mode. | std | derived | medium |
| PFD-161 | 02537-03a#fig-3-12 | In reversion the flight instruments have the size and the places that they have in Split Mode of the left flight display, with the pane at their left. | std | derived | medium |

### Attitude

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-005 | 02537-03a#s2-1-attitude-indicator | The sky is blue, the ground brown, and a white line between them is the horizon. It is the zero of the pitch scale. | std | sourced | high |
| PFD-153 | 02537-03a#fig-2-1, 02537-03a#fig-2-2, 02537-03a#fig-2-8 | The sky is 1, 86, 167 (red, green, blue of 255) at the top and gets lighter down to 89, 130, 194 at the horizon. The ground is 167, 95, 41 there and gets darker down to 101, 67, 32. | std | derived | medium |
| PFD-006 | 02537-03a#s2-1-attitude-indicator, 02537-03a#fig-2-8 | Pitch scale: a major mark every 5°, with its figure at both ends. The figures below the horizon have no sign. | std | sourced | high |
| PFD-007 | 02537-03a#s2-1-attitude-indicator | Pitch scale: a minor mark every 2.5° from 20° below to 20° above the horizon. | std | sourced | high |
| PFD-008 | 02537-03a#s2-1-attitude-indicator | Roll scale: a white triangle that points down at zero. Each side has major marks at 30° and 60° and minor marks at 10°, 20° and 45°. | std | sourced | high |
| PFD-009 | 02537-03a#s2-1-attitude-indicator, 02537-03a#fig-2-9 | The roll scale and its triangle stand still. The pointer below turns with the horizon and points at the bank. | std | sourced | high |
| PFD-010 | 02537-03a#s2-1-attitude-indicator, 02537-03a#fig-2-9 | Slip and skid: a white bar below the roll pointer goes round with it. When the flight is not coordinated it leaves the pointer sideways, in a slip into the turn and in a skid out of it. | std | sourced | high |
| PFD-011 | 02537-03a#s2-1-attitude-indicator, 02537-03a#s2-1-changing-the-flight-director-aircraft-symbol-format, 02537-03a#fig-2-10 | The symbol of the aircraft has two forms, 'Single Cue' and 'Dual Cue'. They are chosen in 'Avionics Settings', tab 'System', field 'Flight Director', for both flight displays together. | std | sourced | medium |

### Airspeed

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-012 | 02537-03a#s2-1-airspeed-indicator | Airspeed is a moving tape with rolling figures in the pointer. Tape: labels and major ticks every 10 kt. | std | sourced | high |
| PFD-013 | 02537-03a#s2-1-airspeed-indicator | Airspeed: the scale starts at 40 kt; 80 kt of it are in view. | std | sourced | high |
| PFD-014 | 02537-03a#s2-1-airspeed-indicator, 02537-03a#fig-2-3 | The airspeed pointer is black with white figures. It is red from the maximum operating speed on, which is an airspeed (VMO) or a Mach number (MMO), and in the range of low speed. | std | sourced | high |
| PFD-015 | 02537-03a#s2-1-airspeed-indicator, 02537-03a#fig-2-3 | The Mach number stands below the tape as 'M' and three decimals without a zero before the point ('M .668'). It comes at Mach 0.450 and goes below Mach 0.4. | std | sourced | high |
| PFD-016 | 02537-03a#s2-1-airspeed-indicator | The Mach number has the colour of the airspeed pointer. | std | sourced | high |
| PFD-017 | 02537-03a#s2-1-airspeed-indicator | Above the maximum operating speed, which is VMO or MMO depending on the altitude, the tape has a strip striped in red and white. | std | sourced | high |
| PFD-018 | 02537-03a#s2-1-airspeed-indicator | A tone sounds when the airspeed goes beyond the maximum. | std | sourced | high |
| PFD-019 | 02537-03a#s2-1-airspeed-indicator, 02537-03a#fig-2-3 | Range of low speed: a solid red strip up to 1.1 times the stall speed VS1, which the angle of attack computer keeps up to date. It comes two seconds after takeoff. | std | sourced | high |
| PFD-020 | 02537-03a#s2-1-airspeed-indicator, 02537-03a#fig-2-3 | Approach speed cue: a green ring at the edge of the tape, for about 1.3 times the present stall speed. It comes two seconds after takeoff. | std | sourced | high |
| PFD-021 | 02537-03a#s2-1-airspeed-indicator | Airspeed trend: a magenta line beside the tape, at its right, from the tip of the pointer to about the airspeed that is expected in six seconds. | std | sourced | high |
| PFD-022 | 02537-03a#s2-1-airspeed-indicator | The airspeed trend is not there on the ground, at a constant speed, or when data for it are missing. | std | sourced | high |
| PFD-165 | 02537-03a#s2-1-airspeed-indicator | The airspeed trend is there from 1 kt in six seconds on. The acceleration behind it is smoothed over a second and is known after a second of airspeed. A line that would leave the tape, or go below the beginning of the scale, ends there. | std | assumed | medium |
| PFD-023 | 02537-03a#s2-1-airspeed-indicator | When the airspeed trend crosses the maximum operating speed, the airspeed or the Mach number turns amber. | std | sourced | high |
| PFD-024 | 02537-03a#s2-1-airspeed-indicator | The airspeed reference stands above the tape, magenta when the flight plan sets it and cyan when the pilot does, and the tape has a bug at that speed. | std | sourced | high |
| PFD-025 | 02537-03a#fig-2-3 | The bug of a reference set by the pilot is solid cyan, that of the flight plan a hollow magenta triangle. Both can be on the tape at the same time. | std | sourced | medium |
| PFD-026 | 02537-03a#s2-1-airspeed-indicator, 02537-03a#tab-7-4 | A reference set by the pilot is an airspeed of at most VMO less 4 kt. | std | derived | high |
| PFD-027 | 02537-03a#s2-1-airspeed-indicator | A reference set by the pilot that lies outside the part of the tape in view has its bug at the nearer end. | std | sourced | medium |

### Speed bugs

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-028 | 02537-03a#s2-1-airspeed-indicator, 02537-03a#tab-2-1 | The speed bugs that are on stand at the right of the airspeed tape at their speeds: takeoff '1', 'R', '2' and 'ENR', landing 'RF' and 'AP'. | std | sourced | medium |
| PFD-029 | 02537-03a#tab-2-1 | A speed bug whose value the crew gave is cyan on black. | std | sourced | medium |
| PFD-030 | 02537-03a#s2-1-airspeed-indicator | The start of the system resets the values of the speed bugs and puts the bugs off. | std | sourced | medium |
| PFD-031 | 02537-03a#s2-1-airspeed-indicator | The takeoff bugs go when the airspeed is above 200 kt. | std | sourced | medium |
| PFD-032 | 02537-03a#s2-1-airspeed-indicator | 'Speed Bugs' has the tabs 'Takeoff' and 'Landing'. It opens on the ground with the first and in the air with the second. | std | sourced | medium |
| PFD-033 | 02537-03a#s2-1-airspeed-indicator | 'Speed Bugs': a speed without a value has cyan dashes ('---'), its button is subdued and its bug is not on the tape. | std | sourced | medium |
| PFD-034 | 02537-03a#s2-1-airspeed-indicator | 'Speed Bugs': a value that the crew entered is cyan and has a pencil beside it. Where a takeoff speed cannot be lower than another one, the system enters the lowest possible value itself, in cyan too. | std | sourced | medium |
| PFD-163 | 02537-03a#s2-1-airspeed-indicator, 02537-03a#fig-2-7 | VR is never below V1, nor V2 below VR. When the crew enters one that is higher than a later one, the later one gets that value, also when it had none. One that the crew enters too low gets the value of the one before it. | std | derived | medium |
| PFD-164 | 02537-03a#s2-1-airspeed-indicator | The entry of a speed leaves its bug on or off as it was. | std | assumed | medium |
| PFD-035 | 02537-03a#s2-1-airspeed-indicator | 'Speed Bugs': values that the system worked out as takeoff and landing data are magenta. | std | assumed | medium |
| PFD-036 | 02537-03a#s2-1-enabling-disabling-all-takeoff-or-landing-vspeed-bugs, 02537-03a#s2-1-restoring-all-vspeed-defaults | 'Speed Bugs': 'All On' and 'All Off' act on every bug of the open tab. 'Restore All Defaults' resets the values of both tabs and puts every bug off. | std | sourced | medium |

### Altitude

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-037 | 02537-03a#s2-1-altimeter | Altitude is a moving tape with rolling figures in a black pointer. Tape: labels and major ticks every 500 ft, and a minor tick every 100 ft. | std | sourced | high |
| PFD-038 | 02537-03a#s2-1-altimeter | Altitude: 1100 ft of the scale are in view. | std | sourced | high |
| PFD-039 | 02537-03a#s2-1-altimeter | Altitude trend: a magenta line along the left edge of the tape to about the altitude that is expected in six seconds. It is not there at a constant altitude or when data for it are missing. | std | sourced | high |
| PFD-166 | 02537-03a#s2-1-altimeter | The altitude trend is there from 50 fpm on. A line that would leave the tape ends there. | std | assumed | medium |
| PFD-040 | 02537-03a#s2-1-selected-altitude, 02537-03a#fig-2-14 | The selected altitude stands above the tape beside the symbol of its bug. The cyan bug is at that altitude on the tape, or at the nearer end when that part is not in view. | std | sourced | high |
| PFD-041 | 02537-03a#s2-1-setting-the-selected-altitude | Knob 'ALT': a turn changes the selected altitude in steps of 1000 ft, held down it does so in steps of 100 ft. | std | sourced | high |
| PFD-042 | 02537-03a#s2-1-setting-the-selected-altitude | With the boxes in metres on, knob 'ALT' stops at steps of 100 m too, and held down at steps of 10 m. | std | derived | medium |
| PFD-043 | 02537-03a#s2-1-setting-the-selected-altitude | The minimum altitude, when one is set, is also a value that the selected altitude can take. | std | sourced | medium |
| PFD-169 | 02537-03a#s2-1-setting-the-selected-altitude | Knob 'ALT' stops at a minimum altitude that is no whole hundred when a step would go past it, whether it is held down or not. The next click goes on from the hundred before it. | std | assumed | medium |
| PFD-044 | 02537-03a#s2-1-selected-altitude, 02537-03a#fig-2-15 | Boxes in metres: the selected altitude in cyan ('390M') below the one in feet, the present altitude in white ('473M') above the pointer. | std | sourced | medium |
| PFD-045 | 02537-03a#s2-4-altitude-alerting, 02537-03a#fig-2-53 | At 1000 ft from the selected altitude, the selected altitude turns to black on cyan and flashes for five seconds. | std | sourced | high |
| PFD-046 | 02537-03a#s2-4-altitude-alerting, 02537-03a#fig-2-53 | At 200 ft from the selected altitude, the selected altitude turns to cyan on black and flashes for five seconds. | std | sourced | high |
| PFD-047 | 02537-03a#s2-4-altitude-alerting, 02537-03a#fig-2-53 | More than 200 ft away again after the selected altitude was reached: a tone, and the selected altitude turns to black on amber and flashes for five seconds. | std | sourced | high |
| PFD-048 | 02537-03a#s2-4-altitude-alerting | A change of the selected altitude starts the altitude alerts anew. | std | sourced | high |

### Altimeter setting

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-049 | 02537-03a#fig-2-14, 02537-03a#fig-2-15 | The altimeter setting stands in cyan below the altitude tape, in inches of mercury with two decimals ('29.92IN') or in whole hectopascals ('1013HPA'). | std | sourced | high |
| PFD-050 | 02537-03a#s2-1-altimeter-setting, 02537-03a#fig-2-12 | Standard pressure is 29.92 inches of mercury. While it is set, 'STD BARO' stands in place of the figures. | std | sourced | high |
| PFD-051 | 02537-03a#s2-1-altimeter-setting, 02537-03a#fig-2-11 | A turn of knob 'BARO' while standard pressure is set prepares another setting. It stands with 'PRE' above 'STD BARO' ('PRE 29.91IN'), 'PRE' in white and the value in grey, and does not act yet. | std | sourced | high |
| PFD-052 | 02537-03a#s2-1-altimeter-setting, 02537-03a#s2-1-selecting-the-altimeter-barometric-pressure-setting | A push of knob 'BARO' makes the prepared setting the one in use. | std | sourced | high |
| PFD-053 | 02537-03a#s2-1-changing-altimeter-barometric-pressure-setting-units, 02537-03a#fig-2-13 | The altimeter setting is amber while those of the two flight displays differ. | std | sourced | high |
| PFD-054 | 02537-03a#s2-1-syncing-altimeter-baro-pressure | 'Avionics Settings', tab 'System', button 'Sync Altimeter BARO Pressure Settings': with 'On' both flight displays have one altimeter setting. | std | sourced | high |
| PFD-055 | 02537-03a#s2-1-syncing-altimeter-baro-pressure | When either display controller fails, the right side takes the altimeter setting of the left. | std | sourced | high |
| PFD-056 | 02537-03a#s2-1-barometric-transition-altitude-alert, 02537-03a#s1-5-configuring-the-baro-transition-alerts | The altimeter setting flashes in cyan when the aircraft climbs through the transition altitude and standard pressure is not set, or descends through it and standard pressure is still set. | std | sourced | high |
| PFD-057 | 02537-03a#s2-1-setting-the-baro-transition-alert, 02537-03a#s1-5-configuring-the-baro-transition-alerts, 02537-03a#fig-2-16 | 'Avionics Settings', tab 'Alerts': 'BARO Transition ALT Climb' and 'BARO Transition LVL Descent' each switch the alert for one direction, and the field beside each holds its altitude. | std | sourced | medium |
| PFD-058 | 02537-03a#s2-1-setting-the-baro-transition-alert, 02537-03a#fig-2-16 | The keypad for the transition altitude has 'Revert to Published'. After 'OK' the published value is back. | std | sourced | medium |

### Vertical speed

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-059 | 02537-03a#s2-1-vertical-speed-indicator-vsi, 02537-03a#fig-2-14 | Vertical speed is a scale that stands still, with labels and long ticks at 2000, 4000 and 6000 fpm up and down and minor ticks every 1000 fpm. The labels are in thousands without a sign ('2', '4', '6'). Zero has no mark. | std | sourced | high |
| PFD-060 | 02537-03a#s2-1-vertical-speed-indicator-vsi, 02537-03a#fig-2-14 | The pointer of the vertical speed has the rate in feet a minute inside when it is greater than 100 fpm, a descent with a minus ('-800'). | std | sourced | high |
| PFD-061 | 02537-03a#s2-1-vertical-speed-indicator-vsi | A climb or descent of more than 6000 fpm leaves the pointer at the end of the scale, with the rate inside. | std | sourced | high |

### Compass

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-062 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#fig-2-31 | The compass turns so that the present heading is at the top. It has letters for the cardinal points and labels every 30°, in tens ('3' for 30°). | std | sourced | high |
| PFD-063 | 02537-03a#s2-1-horizontal-situation-indicator-hsi | Compass: major ticks every 10°, minor ticks every 5°. | std | sourced | high |
| PFD-129 | 02537-03a#fig-2-22, 02537-03a#fig-2-34, 02537-03a#fig-2-23 | Around the compass are white marks that stand still, 45°, 90° and 135° to each side of the top. With 'HSI Map' they are white triangles, 45° and 90° to each side. | std | sourced | medium |
| PFD-152 | 02537-03a#fig-2-22, 02537-03a#fig-2-31, 02537-03a#s1-3-annunciations | In the middle of the compass stands a white symbol of the aircraft from above, its nose up. It is there without a heading too. | std | sourced | medium |
| PFD-155 | 02537-03a#s1-3-annunciations | Without a valid value 'TAS', 'GS', 'ISA' and 'UTC' keep their names, and a dark amber field with an amber X stands where the figures would be. | std | assumed | medium |
| PFD-064 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#fig-2-24 | The present heading stands above the compass in three figures ('360°'). | std | sourced | high |
| PFD-065 | 02537-03a#s2-1-horizontal-situation-indicator-hsi | A magenta diamond on the compass is the present track over the ground. | std | sourced | high |
| PFD-066 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#fig-2-24 | The selected heading is a cyan bug on the compass, and stands in cyan after 'HDG' at the upper left of it. | std | sourced | high |
| PFD-067 | 02537-03a#s2-1-adjusting-the-selected-heading | Knob 'HDG': a turn sets the selected heading of both flight displays, a push makes it equal to the present heading. | std | sourced | high |
| PFD-068 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#fig-2-34 | At the upper right of the compass stands 'DTK' with the desired track in magenta when the flight plan is the source, and 'CRS' with the selected course in green when it is a VOR or a localizer. | std | sourced | high |
| PFD-069 | 02537-03a#s2-1-adjusting-the-selected-course, 02537-03a#s7-4-changing-the-selected-course-while-in-a-navigation-mode | Knob 'CRS': a turn sets the selected course of the flight display of its side. A push makes the course equal to the bearing of the station or active waypoint, which centres the deviation. | std | sourced | high |
| PFD-070 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#fig-2-23 | With 'HSI Map' the compass is an arc of 210° with the map in it. A bug of the selected heading that would be outside the arc stands at its edge. | std | sourced | medium |
| PFD-071 | 02537-03a#s2-1-adjusting-the-selected-course, 02537-03a#s2-1-changing-the-navigation-angle-setting, 02537-03a#fig-2-25 | Headings, tracks, courses and bearings are magnetic or true. True ones have a 'T' after the sign for degrees ('360°T'). | std | sourced | high |
| PFD-072 | 02537-03a#s2-1-changing-the-navigation-angle-setting, 02537-03a#fig-2-26 | The north is set in 'Avionics Settings', tab 'Units', field 'NAV Angle': 'Magnetic ( ° )' or 'True ( °T )'. | std | sourced | medium |
| PFD-073 | 02537-03a#s2-1-hsi-track, 02537-03a#fig-2-27 | When the magnetometer has failed and the satellites still give the track, the compass turns by the track. 'TRK' and the figures above the compass are magenta, and 'HDG' in black on white at their right says that the heading is missing. The white triangle and the ticks of the turn rate are not there. | std | sourced | high |
| PFD-074 | 02537-03a#s2-1-hsi-track, 02537-03a#s2-1-manually-selecting-hsi-track, 02537-03a#fig-2-28 | The pilot can also choose the track for the compass with the softkey 'HSI Track'. The track is then at the top, with 'TRK' and its figures in magenta, and the white triangle moves to the present heading. The ticks of the turn rate stay. | std | sourced | high |
| PFD-075 | 02537-03a#fig-2-29, 02537-03a#fig-2-27, 02537-03a#s1-3-magnetometer-failure | Without heading and track a red X lies in place of the figures above the compass. 'HDG' stands in black on white at their right. The white triangle and the ticks of the turn rate are not there. | std | derived | high |
| PFD-076 | 02537-03a#s2-5-directional-gyro-dg-modes, 02537-03a#fig-2-64 | While the heading follows the magnetometer its figures are white, or amber when the magnetometer is not reliable or missing. | std | assumed | high |
| PFD-077 | 02537-03a#s2-5-directional-gyro-dg-modes, 02537-03a#fig-2-64 | While the heading runs free 'FREE' stands beside it in white. The figures are cyan without a reliable magnetometer and amber with one. | std | assumed | high |
| PFD-078 | 02537-03a#s2-5-directional-gyro-dg-modes, 02537-03a#fig-2-64 | While a free heading goes back to the magnetometer 'ALN' stands beside it. The figures are white when it is done. | std | assumed | high |

### Turn rate

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-079 | 02537-03a#s2-1-turn-rate-indicator, 02537-03a#fig-2-30 | Turn rate: above the compass are ticks for half the standard rate (9°) and for the standard rate (18°), left and right of the lubber line. | std | derived | high |
| PFD-080 | 02537-03a#s2-1-turn-rate-indicator, 02537-03a#fig-2-30 | A magenta arc from the lubber line shows the turn rate. It ends at the heading that is expected in six seconds. | std | sourced | high |
| PFD-081 | 02537-03a#s2-1-turn-rate-indicator, 02537-03a#fig-2-30 | At more than 4° a second the arc of the turn rate ends in an arrowhead, and its end is no heading any more. | std | sourced | high |

### Units of the other side

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-156 | 02537-03a#s2-5-reversionary-sensor-annunciations, 02537-03a#tab-2-7 | A flight display takes attitude and heading, the air data and the values of the satellites from the units of its own side. The crew can have it take the first two from the other side. | std | sourced | high |
| PFD-157 | 02537-03a#tab-2-7, 02537-03a#fig-2-63 | While both displays take one unit, both name it: 'BOTH ON' with 'AHRS', 'ADC' or 'GPS' and its number, 1 for the left side and 2 for the right one ('BOTH ON ADC2'). | std | sourced | high |
| PFD-158 | 02537-03a#tab-2-7 | A display that alone takes a unit of the other side names it after 'USING' ('USING ADC2'). | std | sourced | medium |
| PFD-159 | 02537-03a#s1-3-gps-receiver-operation | Both displays take the receiver that gives the better solution, without the crew. When only one gives any, that is the one. | std | sourced | high |
| PFD-160 | 02537-03a#fig-2-63 | These words are amber, at the upper left of the scale of the bank, one line for each unit: attitude and heading first, the air data below. | std | derived | medium |

### Missing values of the flight instruments

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-136 | 02537-03a#s1-3-annunciations | Without a valid pitch or bank the attitude is a dark red field with a red X from corner to corner. Sky, ground, horizon, pitch scale and slip bar are not there. The roll scale with its triangle, the roll pointer at zero and the symbol of the aircraft stand in it, reddened. | std | sourced | high |
| PFD-137 | 02537-03a#s1-3-annunciations | Without a valid airspeed its tape is a dark red field with a red X from corner to corner. The ticks stand in it, reddened. Figures and pointer are not there. | std | sourced | high |
| PFD-138 | 02537-03a#s1-3-annunciations | Without a valid altitude its tape is a dark red field with a red X from corner to corner. The ticks stand in it, reddened. Figures and pointer are not there. | std | sourced | high |
| PFD-139 | 02537-03a#s1-3-annunciations | Without a valid vertical speed its scale is a dark amber field with an amber X from corner to corner. The ticks and the mark at zero stand in it, dimmed. Figures and pointer are not there. | std | sourced | high |
| PFD-140 | 02537-03a#tab-2-6, 02537-03a#s2-4-comparator-annunciations, 02537-03a#fig-2-62 | A value that does not come from its sensor has its name in black on a white plate: 'PIT', 'ROL', 'IAS', 'ALT', 'HDG'. 'ROL' and 'PIT' stand side by side left of the selected altitude, in this order. | std | sourced | high |
| PFD-141 | 02537-03a#tab-2-6 | The plate 'IAS' stands on the tape of the airspeed and 'ALT' on that of the altitude, below the place where the lines of the cross meet. | std | assumed | medium |
| PFD-142 | 02537-03a#s1-3-annunciations | A Mach number that is lost while the airspeed is valid leaves its box with a red X and no figures, at any airspeed and also on the ground. When the airspeed is lost as well, the box is not there. | std | assumed | medium |
| PFD-143 | 02537-03a#s1-3-annunciations | Without a value for slip the bar below the roll pointer is not there. | std | assumed | medium |
| PFD-144 | 02537-03a#s1-3-annunciations, 02537-03a#fig-2-29 | Without heading and track the ticks of the compass stand still, one of the long ones at the top, and it has no letters or figures. The marks around it stay. | std | derived | high |
| PFD-145 | 02537-03a#s2-1-turn-rate-indicator, 02537-03a#fig-2-29 | Without a rate of turn its arc and its ticks are not there. | std | assumed | medium |
| PFD-146 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#s1-3-annunciations | Without a track the diamond is not on the compass. | std | assumed | medium |
| PFD-147 | 02537-03a#s1-3-annunciations | While the unit for attitude and heading aligns, 'HDG ALIGN' stands in white on the compass, the box above it is empty and 'HDG' stands in black on white at its right. The compass has ticks and no letters. | std | sourced | medium |
| PFD-148 | 02537-03a#s1-3-annunciations, 02537-03a#tab-2-5 | 'GPS LOI' in black on amber stands left of the compass when the position by satellite is missing or not good enough for navigation. | std | sourced | high |
| PFD-167 | 02537-03a#tab-2-5, 02537-03a#fig-2-61 | When the position by satellite is good again 'GPS INTEG OK' stands left of the compass for five seconds, in white on black, one word below the other. | std | sourced | high |
| PFD-168 | 02537-03a#tab-2-5 | A position is good enough while its receiver vouches for it. The first good one after the power came is not called good again. | std | assumed | medium |
| PFD-149 | 02537-03a#fig-2-62 | An altimeter setting that is not known has cyan dashes ('----') in its box. | std | assumed | medium |
| PFD-150 | 02537-03a#s1-3-annunciations | A Mach number that is valid stays in its box while the airspeed is lost. | std | assumed | medium |
| PFD-151 | 02537-03a#s2-4-comparator-annunciations | While the attitude is crossed out both plates stand there, 'ROL' and 'PIT', also when only one of the two values is missing. | std | assumed | medium |

### Course deviation

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-082 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#fig-2-33 | The course pointer is an arrow over the compass in the direction of the course: a single line for the flight plan, 'VOR1' and 'LOC1', a double line for 'VOR2' and 'LOC2'. | std | sourced | high |
| PFD-083 | 02537-03a#s2-1-course-deviation-indicator-cdi, 02537-03a#fig-2-32 | Between the two ends of the course pointer a bar moves sideways along a scale with two dots on each side and shows how far off the course the aircraft is. | std | sourced | high |
| PFD-084 | 02537-03a#s2-1-course-deviation-indicator-cdi | The name of the source, the course pointer and the bar are magenta for the flight plan and green for a VOR or a localizer. | std | sourced | high |
| PFD-085 | 02537-03a#s2-1-course-deviation-indicator-cdi | The bar is not there while the deviation is not valid. | std | sourced | high |
| PFD-086 | 02537-03a#s2-1-course-deviation-indicator-cdi | With a VOR or a localizer the first dot is a deviation of 5° and the second one of 10°. | std | sourced | high |
| PFD-087 | 02537-03a#s2-1-course-deviation-indicator-cdi, 02537-03a#fig-2-32 | With the flight plan as source and the bar beyond the second dot, 'XTK' and the distance from the course stand below the symbol of the aircraft ('1.25NM'). | std | sourced | high |
| PFD-088 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#fig-2-32, 02537-03a#fig-2-33, 02537-03a#fig-2-34 | A small arrow on the course pointer says whether the course leads to or from the station or waypoint. It is there with the flight plan and with a VOR that is received, not with a localizer. Past the station it turns over, so that its tip is towards the aircraft's tail. | std | derived | high |
| PFD-089 | 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#s2-1-course-deviation-indicator-cdi, 02537-03a#fig-2-23, 02537-03a#fig-2-2 | With 'HSI Map' the scale of the deviation is above the present heading, between the name of the source and the phase of flight. With the flight plan as source and a deviation beyond the second dot, the distance from the course stands in the middle of the scale ('1.44NM'). | std | derived | high |
| PFD-090 | 02537-03a#s2-1-horizontal-situation-indicator-hsi | With 'HSI Map' the deviation is an arrowhead for the flight plan and a VOR and a diamond for a localizer. The arrowhead also says to or from. | std | derived | high |
| PFD-091 | 02537-03a#s2-1-fms-gps-cdi-scaling, 02537-03a#tab-2-3 | With the flight plan as source the compass names the phase of flight in magenta ('RNP 1.00', 'LNAV'), in amber when there is reason for caution. PFD-131 says when a value of the pilot stands there. | std | sourced | high |
| PFD-130 | 02537-03a#s2-1-fms-gps-cdi-scaling | On a leg of the flight plan that is a heading, 'HDG LEG' stands in magenta below the symbol of the aircraft. | std | sourced | high |
| PFD-092 | 02537-03a#s2-1-obs-mode, 02537-03a#s2-1-horizontal-situation-indicator-hsi, 02537-03a#fig-2-38 | With the flight plan as source 'OBS' can be switched on. 'OBS' then stands at the lower right of the symbol of the aircraft, or with 'HSI Map' at the right of the compass, and the course box says 'CRS' in place of 'DTK', in magenta too. | std | assumed | medium |
| PFD-093 | 02537-03a#s2-1-enabling-disabling-obs-mode-while-navigating-a-gps-flight, 02537-03a#fig-2-39 | Past the missed approach point the waypoints do not follow each other by themselves. 'SUSP' stands at the lower right of the symbol of the aircraft, and on the softkey in place of 'OBS'; a press of it lets them go on. | std | sourced | high |
| PFD-094 | 02537-03a#tab-2-3, 02537-03a#s2-1-course-deviation-indicator-cdi | Second dot with the flight plan as source, as the system sets it: 0.3 NM for departure and missed approach, 1.0 NM in the terminal area, 2.0 NM enroute, 4.0 NM over the ocean. | std | sourced | high |
| PFD-131 | 02537-03a#s2-1-changing-the-selected-fms-cdi-setting, 02537-03a#s2-1-fms-gps-cdi-scaling | 'FMS Sensors', tab 'RNP/EPE', field 'RNP': the pilot can enter 0.30 to 2.00 NM for the second dot, but no more than the phase of flight allows. A value smaller than that of the system for enroute or the terminal area takes its place, on the scale and in the name of the phase of flight. | std | sourced | high |
| PFD-095 | 02537-03a#s2-1-course-deviation-indicator-cdi, 02537-03a#fig-2-33 | With the flight plan as source, the course of an active approach by localizer or VOR is shown beforehand as a dashed grey pointer. The name of the receiver and the course stand below the symbol of the aircraft, in grey too ('LOC1 190°'). | std | sourced | medium |
| PFD-096 | 02537-03a#s2-1-changing-navigation-sources, 02537-03a#s4-3-nav-radio-selection-and-activation | When both flight displays have the same VOR or localizer as source and are not kept equal, its name and the deviation are amber on both. | std | derived | high |
| PFD-097 | 02537-03a#s2-1-synchronizing-the-cdis, 02537-03a#s2-1-changing-navigation-sources | 'Avionics Settings', tab 'System', field 'Sync CDI': with 'On' both flight displays have the same source and deviation. The choice is kept without power. | std | sourced | medium |

### Bearing pointers

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-098 | 02537-03a#s2-1-bearing-pointers, 02537-03a#fig-2-31 | Two bearing pointers can lie on the compass, both cyan: the first a single line, the second a double one. | std | sourced | medium |
| PFD-099 | 02537-03a#s2-1-bearing-pointers, 02537-03a#fig-2-31 | While a bearing pointer is there, a white ring keeps it apart from the course deviation, which it never covers. | std | sourced | medium |
| PFD-100 | 02537-03a#s2-1-bearing-pointers, 02537-03a#fig-2-31 | For each bearing pointer the source, a small picture of the pointer, the station or waypoint and its distance stand below the compass, the first at the left and the second at the right. | std | sourced | medium |
| PFD-101 | 02537-03a#s2-1-bearing-pointers | A receiver as source of a bearing gives its frequency, and the identifier of the station in place of it when the station is within range. | std | sourced | medium |
| PFD-102 | 02537-03a#s2-1-bearing-pointers | No signal of the station, or no active waypoint: the bearing pointer goes, and dashes stand in place of frequency or identifier. | std | sourced | high |
| PFD-103 | 02537-03a#s2-1-bearing-pointers | Dashes stand for the distance of a bearing source when the satellites do not give it. | std | sourced | medium |
| PFD-104 | 02537-03a#s2-1-bearing-pointers | With a receiver on the frequency of an instrument landing system its bearing pointer is not there. | std | derived | high |

### Wind

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-105 | 02537-03a#s2-2-wind-data, 02537-03a#fig-2-43 | The wind has a box, left of the compass near its top, and is in knots. Its arrows are relative to the heading. | std | sourced | medium |
| PFD-106 | 02537-03a#s2-2-displaying-wind-data, 02537-03a#fig-2-43 | The box of the wind has one of three forms: two arrows for the parts along and across the heading, each with its speed; one arrow and the speed; one arrow, the direction in degrees and the speed. | std | sourced | medium |
| PFD-107 | 02537-03a#s2-2-wind-data, 02537-03a#fig-2-43 | Without valid wind the box says 'NO WIND DATA'. | std | sourced | medium |

### Minimums

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-108 | 02537-03a#s2-4-minimum-altitude-alerting, 02537-03a#fig-2-2 | A minimum altitude that is set stands at the lower left of the altimeter after 'BARO MIN', or 'COMP MIN' when it is corrected for temperature ('257FT'). | std | sourced | high |
| PFD-109 | 02537-03a#s2-4-minimum-altitude-alerting, 02537-03a#fig-2-55 | The minimum altitude has a bug on the altitude tape when that part is in view. | std | sourced | high |
| PFD-110 | 02537-03a#s2-4-minimum-altitude-alerting | More than 100 ft above the minimum altitude its figures are cyan. The bug is cyan too, or magenta for 'COMP MIN'. | std | derived | high |
| PFD-111 | 02537-03a#s2-4-minimum-altitude-alerting, 02537-03a#fig-2-55 | From 100 ft above the minimum altitude on, figures and bug are white. | std | sourced | high |
| PFD-112 | 02537-03a#s2-4-minimum-altitude-alerting, 02537-03a#fig-2-55 | At the minimum altitude figures and bug turn amber, and a voice says "Minimums, Minimums". | std | sourced | high |
| PFD-113 | 02537-03a#s2-4-minimum-altitude-alerting | There is no alert of the minimum altitude on the ground, nor before the aircraft has been 150 ft above it. | std | sourced | high |
| PFD-114 | 02537-03a#s2-4-minimum-altitude-alerting | After the minimum altitude was reached, a climb to 50 ft above it ends its alerts. | std | sourced | high |
| PFD-162 | 02537-03a#s2-4-minimum-altitude-alerting | After that the alerts begin anew when the minimum altitude is set again and after a landing. | std | assumed | medium |
| PFD-115 | 02537-03a#s2-4-minimum-altitude-alerting | The minimum altitude is taken away when an approach is loaded, also if there was none before, when the approach is deleted and when the power goes off. | std | derived | high |
| PFD-116 | 02537-03a#s2-4-setting-the-minimum-altitude-alert-and-bug, 02537-03a#fig-2-56 | 'Minimums' has a button for the source, which opens 'Minimums Source' with 'Off', 'Baro' and 'Temp Comp', and a keypad for 0 to 16,000 ft. 'Off' is chosen at first. | std | sourced | medium |
| PFD-117 | 02537-03a#s2-4-setting-the-minimum-altitude-alert-and-bug | The choice of another source leaves the value of a minimum altitude as it was, until the power goes off. | std | sourced | medium |
| PFD-118 | 02537-03a#s2-4-setting-the-minimum-altitude-alert-and-bug | 'Temp Comp' also asks for a temperature. The flight displays show such a minimum when the active flight plan has an airport. | std | sourced | medium |

### Engine indications

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| EIS-001 | 02537-03a#fig-3-1, 02537-03a#fig-3-2, 02537-03a#s3-1 | The engine indications are a strip at the left of the multi-function display, about 22 % of its width. | std | derived | medium |
| EIS-002 | 02537-03a#fig-3-2 | From the top: a dial 'N1%' and one 'ITT°C' for each engine, then the lines 'N2%', 'OIL PSI', 'OIL°C' and 'FUEL PPH'; below them the air at the left and the fuel at the right. The left engine is at the left of the names, the right one at the right. | std | sourced | high |
| EIS-003 | 02537-03a#s3-1 | In normal operation the pointers are white and the figures green. | std | sourced | high |
| EIS-004 | 02537-03a#s3-1 | A value that asks for caution has pointer and figures in amber, one that is a warning has them in red. | std | sourced | high |
| EIS-005 | 02537-03a#s3-1 | Figures of 'N2%' in the range of caution are amber on black, in that of a warning red on white. | std | sourced | high |
| EIS-006 | 02537-03a#s3-1 | A value beyond the range of its display has white dashes in place of the figures. | std | sourced | high |
| EIS-007 | 02537-03a#s3-1 | An amber X lies over the dial and the figures of a value whose sensor gives nothing or nothing valid. | std | sourced | high |
| EIS-008 | 02537-03a#s3-1 | Four amber dashes stand in place of a missing 'N2%'. | std | sourced | high |
| EIS-009 | 02537-03a#s3-1, 02537-03a#fig-3-2 | 'N1%' is the speed of the fan, on a dial and with one decimal in a box below it. | std | sourced | high |
| EIS-010 | 02537-03a#fig-3-2, 02537-03a#s3-1 | The scale of a dial is green in the normal range, amber from the limit of caution and red from that of the warning on. Both limits have a mark that goes inward. | std | derived | high |
| EIS-011 | 02537-03a#s3-1, 02537-03a#fig-3-2 | 'ITT°C' is the temperature between the stages of the turbine, on a dial and in whole degrees Celsius in a box below it. | std | sourced | high |
| EIS-012 | 02537-03a#s3-1 | While an engine is started the colours of its scale of 'ITT°C' are those for the start. | std | sourced | high |
| EIS-013 | 02537-03a#s3-1 | 'START' stands outside of the dial 'ITT°C' while the starter of that engine turns it, in green, and in black on amber above 45 % 'N2%'. | std | sourced | high |
| EIS-014 | 02537-03a#s3-1 | A red 'FIRE' stands on the dial 'ITT°C' of an engine while its detector of fire speaks. | std | sourced | high |
| EIS-015 | 02537-03a#s3-1, 02537-03a#fig-3-2 | 'N2%' is the speed of the core with one decimal. | std | sourced | high |
| EIS-016 | 02537-03a#s3-1 | A green 'IGN' stands outside of the figures of 'N2%' while the igniters of that engine have power. | std | sourced | medium |
| EIS-017 | 02537-03a#s3-1 | 'SYNC' stands between the figures of 'N1%' while the fans are kept at one speed: in green with the wheels up, in black on amber with the wheels down. | std | sourced | medium |
| EIS-018 | 02537-03a#s3-1 | A green 'SYNC' stands above 'N2%' while the cores are kept at one speed. | std | sourced | medium |
| EIS-019 | 02537-03a#s3-1 | 'CLB', 'CRU' or 'TO' stands in green above the dial 'N1%' of an engine while its thrust lever is in that detent. | std | sourced | medium |
| EIS-020 | 02537-03a#s3-1 | A bug on the scale of 'N1%' and figures in the dial show the reference: cyan when the crew has set it, magenta when the performance data give it. | std | sourced | medium |
| EIS-021 | 02537-03a#s3-1, 02537-03a#fig-3-2 | The pressure of the oil is in 'PSI', its temperature in degrees Celsius. | std | sourced | high |
| EIS-022 | 02537-03a#s3-1, 02537-03a#fig-3-1 | The fuel flow of each engine is in pounds an hour. | std | sourced | high |
| EIS-023 | 02537-03a#s3-1, 02537-03a#fig-3-2 | 'RAT°C', 'SAT°C' and the difference from the standard atmosphere, 'ISA°C' after a small triangle, are whole degrees and always white. The difference always has its sign. | std | sourced | medium |
| EIS-024 | 02537-03a#s3-1 | 'RAT°C' is the temperature of the still air and what the speed of the aircraft adds to it. | std | sourced | medium |
| EIS-025 | 02537-03a#s3-1 | Without a valid temperature amber dashes stand in place of those of the air. | std | derived | medium |
| EIS-026 | 02537-03a#s3-1, 02537-03a#fig-3-2 | 'FUEL QTY': the fuel in both tanks together after 'TOT', below it that in the left and in the right one, each in a box, in pounds. | std | sourced | high |
| EIS-027 | 02537-03a#s3-1, 02537-03a#fig-3-2 | 'FUEL°C' is the temperature of the fuel in the left and in the right tank, in white. | std | sourced | medium |
| EIS-028 | 02537-03a#s3-1, 02537-03a#s3 | Ranges and limits of the engine indications are those of the aircraft. One whose limit is not known has a white scale without colours. | std | derived | high |
| EIS-029 | 02537-03a#fig-3-3, 02537-03a#fig-3-12 | In reversion the strip takes the part of the display that the flight instruments leave, and about 35 % of its height: the engines at the left, beside them the air and the fuel, and below these two the place of the crew alerts. | std | derived | medium |
| EIS-030 | 02537-03a#fig-3-3 | In reversion the strip has the values, names and colours that it has otherwise. Its dials are smaller, and their figures as high as those of the other values. | std | derived | medium |

### Navigation map

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| MAP-001 | 02537-03a#fig-1-22, 02537-03a#fig-5-8 | The pane 'Navigation Map' in Full Mode reaches from the engine indications to the right edge of the multi-function display, and from the fields with the navigation data down to the lower edge. Its title stands at its top in a bar of the colour of its border. | std | derived | medium |
| MAP-002 | 02537-03a#s5-2-map-orientation | A word at the top left of the pane names what is up: 'HDG UP' the heading, 'TRK UP' the track, 'NORTH UP' north. The heading is up as long as nobody chooses. | std | sourced | high |
| MAP-003 | 02537-03a#fig-5-8 | An arrow with 'N' below that word points to true north, however the map is turned. | std | assumed | medium |
| MAP-004 | 02537-03a#s5-2-map-range, 02537-03a#fig-5-8 | The range stands on the range ring at the upper left of the aircraft. It is the distance from the aircraft to the ring, and about half of that to the upper edge of the map. | std | sourced | high |
| MAP-005 | 02537-03a#fig-5-8 | With north up the aircraft is in the middle of the map with a whole ring around it, and turned to its heading. Otherwise it is lower, and only the part of the ring ahead of it is there. | std | derived | medium |
| MAP-006 | 02537-03a#s5-2-map-orientation, 02537-03a#fig-5-8 | The arc is a compass from magnetic north: a tick every 10 degrees and figures every 30. With the heading up a triangle stands at its top, with the track up a tick on its outside. | std | derived | medium |
| MAP-007 | 02537-03a#tab-5-5 | With a position and without a valid heading a round symbol without a direction stands in place of the aircraft. | std | sourced | high |
| MAP-008 | 02537-03a#s5-2-map-orientation | Without a valid value for what is to be up, north is up, and the word says so. | std | assumed | medium |
| MAP-009 | 02537-03a#s5-12-dead-reckoning-navigation, 02537-03a#tab-5-5 | Without the satellites the position goes on by airspeed and heading, and 'DR' stands in amber on the aircraft. Without either of the two the map says 'NO FMS POSITION'. | std | sourced | high |
| MAP-010 | 02537-03a#s5-12-dead-reckoning-navigation | Before the first position from the satellites, and once a reckoned one is lost, the map has none until the satellites give one again. Then neither the aircraft nor its ring is there. | std | assumed | medium |
| MAP-011 | 02537-03a#s5-2-map-range | A map has 28 ranges: 250, 400, 500, 750 and 1000 feet; 0.25, 0.4, 0.5, 0.75, 1, 1.5, 2.5, 4, 5, 7.5, 10, 15, 25, 40, 50, 75, 100, 150, 250, 400, 500, 750 and 1000 nautical miles. It begins with 15 nautical miles. | std | assumed | medium |
| MAP-012 | 02537-03a#s5-2-map-range | The joystick of the controller that has the map changes its range: clockwise to the next longer one, counter-clockwise to the next shorter one, and at either end it stays. | std | derived | medium |
| MAP-013 | 02537-03a#s5-2-using-map-displays, 02537-03a#fig-1-16 | While the navigation map is shown its button on the first screen reads 'Map Settings' and opens the screen of that name. 'Map Selection' lies between the two only in an aircraft with charts to choose from, and this deck has none. | std | sourced | medium |
| MAP-014 | 02537-03a#fig-5-8 | 'Map Settings': at the left 'Orientation' with what is chosen, 'Map Sync' and 'Map Detail' from above; beside them the tabs 'Sensor', 'Inset Window', 'Aviation', 'Land' and 'Other', and at the right what belongs to the open one. | std | sourced | medium |
| MAP-015 | 02537-03a#s5-2-map-orientation, 02537-03a#fig-5-8 | 'Orientation' opens the window 'Map Orientation' with 'Heading Up', 'Track Up' and 'North Up' from above, the chosen one lit. A touch on one of them turns the map and closes the window. | std | derived | medium |
| MAP-016 | 02537-03a#fig-1-16, 02537-03a#fig-1-17 | In Half Mode each of the two panes has half the width. In a map the aircraft is in the middle of that width, the whole ring is as large as in Full Mode, and the arc is a little smaller and higher. | std | derived | medium |
| MAP-017 | 02537-03a#s5-2-map-settings-synchronization | The maps of the two controllers have each their own range and orientation. | std | derived | medium |

## Options



### ADS-B reception

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-194 | 02537-03a#s1-2-setup-screen | 'ADS-B Status' leads to the state of ADS-B reception. | opt: ADS-B reception | sourced | low |

### Company data link

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-195 | 02537-03a#tab-1-4 | 'ACARS' opens the list of company messages. | opt: company data link | sourced | medium |
| SYS-196 | 02537-03a#s1-2-weather-selection-screen | 'Weather Selection' has 'ACARS Settings', which leads to the settings of the weather from that source. | opt: company data link | sourced | medium |
| SYS-197 | 02537-03a#s1-2-services-screen | 'Services' has 'ACARS' at the first place of the second row. | opt: company data link | sourced | medium |

### Distance measuring equipment

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-119 | 02537-03a#s2-1-dme-information-window-optional, 02537-03a#fig-2-2 | A box above that of the first bearing gives the distance measured by radio: 'DME', the way it is tuned ('NAV1', 'NAV2', 'HOLD'), the distance and the frequency, in this order. | opt: distance measuring equipment | derived | medium |
| PFD-120 | 02537-03a#s2-1-dme-information-window-optional | '_ _ _ NM' stands in place of the measured distance without a valid signal. | opt: distance measuring equipment | sourced | medium |

### Lightning detector

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-198 | 02537-03a#s1-2-weather-selection-screen | 'Weather Selection' has 'Lightning Detector'. | opt: lightning detector | sourced | medium |
| SYS-282 | 02537-03a#tab-1-1 | Full Mode, level of 'PFD Map Settings', after 'Traffic': 'Lightning Detector'. It switches the strokes on the map on and off. | opt: lightning detector | sourced | medium |

### Radio altimeter

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| PFD-121 | 02537-03a#s2-4-radio-altimeter-optional, 02537-03a#fig-2-57 | From 0 to 2500 ft above the ground the height by radio stands after 'RA' at the upper right of the compass. | opt: radio altimeter | sourced | high |
| PFD-122 | 02537-03a#s2-4-radio-altimeter-optional, 02537-03a#tab-2-4 | The height by radio is given to the nearest 5 ft up to 200 ft, 10 ft up to 1500 ft and 50 ft above that. | opt: radio altimeter | sourced | high |
| PFD-123 | 02537-03a#s2-4-setting-the-minimum-altitude-alert-and-bug, 02537-03a#s2-4-radio-altimeter-optional, 02537-03a#fig-2-56 | 'Minimums Source' also has 'Radio Alt', for a minimum of 0 to 2500 ft above the ground. | opt: radio altimeter | derived | medium |
| PFD-124 | 02537-03a#fig-2-57, 02537-03a#fig-2-59 | A minimum by radio stands at the lower left of the altimeter after 'RA MIN' ('285FT'), in cyan above that height and in amber from it on. Its bug on the altitude tape is then amber too. | opt: radio altimeter | derived | high |
| PFD-125 | 02537-03a#s2-4-radio-altimeter-optional, 02537-03a#fig-2-57, 02537-03a#fig-2-58 | With a minimum by radio the height by radio turns from white to amber at that height and stays so below it. | opt: radio altimeter | sourced | high |
| PFD-126 | 02537-03a#s2-4-radio-altimeter-optional, 02537-03a#fig-2-59 | On the altitude tape a line with slanting stripes below it is the ground, as the radio altimeter measures it. | opt: radio altimeter | sourced | high |
| PFD-127 | 02537-03a#s2-4-radio-altimeter-optional, 02537-03a#fig-2-60 | 'RA FAIL' in amber stands in place of the height by radio when its data are not valid. | opt: radio altimeter | sourced | high |
| PFD-128 | 02537-03a#s2-4-radio-altimeter-optional | During the test of the radio altimeter 'RA TEST' stands above its box. | opt: radio altimeter | sourced | medium |

### Satellite radio

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-199 | 02537-03a#s1-2-services-screen | 'Services' has 'Music' at the first place of three rows of three. | opt: satellite radio | sourced | medium |

### Satellite radio weather

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-200 | 02537-03a#s1-2-weather-selection-screen | 'Weather Selection' has 'Satellite Radio Weather'. | opt: satellite radio weather | sourced | medium |
| SYS-201 | 02537-03a#s1-2-setup-screen | 'Satellite Radio Info' leads to the state of the satellite radio and of its weather products. | opt: satellite radio weather | sourced | low |
| SYS-283 | 02537-03a#tab-1-1 | Full Mode, level of 'Data Link Settings', after 'Data Link': 'Storm Cell Movement', 'NEXRAD Animation', 'NEXRAD'. The first two are for on and off. | opt: satellite radio weather | sourced | medium |
| SYS-284 | 02537-03a#tab-1-3 | Split Mode, level of 'Data Link Settings', after 'Data Link': 'NEXRAD', 'Storm Cell Movement'. The second is for on and off. | opt: satellite radio weather | sourced | medium |
| SYS-285 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'NEXRAD', 'NEXRAD Animation' and 'Storm Cell Movement' have a function only while 'Data Link' says 'Satellite Radio'. | opt: satellite radio weather | sourced | medium |
| SYS-286 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'NEXRAD' chooses which reflectivity the map shows, composite or base: 'CMP', 'BAS'. | opt: satellite radio weather | sourced | medium |
| SYS-287 | 02537-03a#tab-1-1, 02537-03a#fig-6-111 | Full Mode, level of 'PFD Map Settings', after 'WX Overlay': 'Satellite Radio Lightning'. It switches the strokes from that supplier on and off. 'Gateway Lightning' has the same place; which of the two is there follows from 'Data Link'. | opt: satellite radio weather | sourced | medium |
| SYS-288 | 02537-03a#tab-1-3 | Split Mode, level of 'Map Overlays', after 'WX Overlay': 'Satellite Radio Lightning'. As in Full Mode it is for on and off and has the same place as 'Gateway Lightning'. | opt: satellite radio weather | sourced | medium |
| SYS-305 | 02537-03a#fig-6-111 | Full Mode, level of 'PFD Map Settings', with the lightning detector as well: the softkeys stand from place 1 on without a gap, 'Satellite Radio Lightning' at place 9, 'METAR' at place 10 and 'Back' at place 11. | opt: satellite radio weather | sourced | medium |

### Satellite telephone

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-202 | 02537-03a#tab-1-4 | 'TEL' opens 'Telephone' and flashes when there is a call. | opt: satellite telephone | sourced | medium |
| SYS-203 | 02537-03a#tab-1-4 | 'SMS' opens 'SMS Text Inbox' and flashes when a message is new. | opt: satellite telephone | sourced | medium |
| SYS-204 | 02537-03a#tab-1-4 | 'GTWY' opens 'Gateway Notification' and flashes when a message is new. | opt: satellite telephone | sourced | medium |
| SYS-205 | 02537-03a#s1-2-weather-selection-screen | 'Weather Selection' has 'Gateway Weather'. | opt: satellite telephone | sourced | medium |
| SYS-206 | 02537-03a#s1-2-services-screen | 'Services' has 'Position Reports' in the first row and 'Gateway Setup' at the last place. | opt: satellite telephone | sourced | medium |
| SYS-207 | 02537-03a#s1-2-services-screen | 'Services' has 'Contacts' in the first row, and 'Satellite Phone' and 'Satellite SMS Text' in the second. | opt: satellite telephone | sourced | medium |
| SYS-208 | 02537-03a#s1-2-setup-screen | 'Gateway Registration' registers the aircraft with the data service and shows the present registration. | opt: satellite telephone | sourced | low |
| SYS-289 | 02537-03a#tab-1-1 | Full Mode, level of 'PFD Map Settings', after 'WX Overlay': 'Gateway Lightning'. It switches the strokes from that supplier on and off. 'Satellite Radio Lightning' has the same place; which of the two is there follows from 'Data Link'. | opt: satellite telephone | sourced | medium |
| SYS-290 | 02537-03a#tab-1-3 | Split Mode, level of 'Map Overlays', after 'WX Overlay': 'Gateway Lightning'. As in Full Mode it is for on and off and has the same place as 'Satellite Radio Lightning'. | opt: satellite telephone | sourced | medium |

### Wireless link

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-209 | 02537-03a#s1-2-setup-screen | 'Wireless Setup' leads to the networks and how well they are secured. | opt: wireless link | sourced | low |
