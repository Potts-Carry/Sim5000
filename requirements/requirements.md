# Requirements

One row is one behaviour that can be tested. The program `rows` reads this file, `steps.md` (which step closes a row), `done.txt` (which steps are finished), `anchors.txt` (which places of the original a row may cite) and `reasons.tsv` (why a row is not `sourced`); `scripts/check-rows.sh` runs it.

- `id`: a group and a number, never used again for something else. SYS system, displays and controllers.
- `source`: where the original says it, as `<document>#<anchor>`, several with a comma between. The document is the maker's number without the leading `190-`, with its revision in lower case. The anchor is a section (`s1-2-button-types`), a figure (`fig-1-7`) or a table (`tab-1-4`), the smallest that holds it. No page numbers. An anchor cited for the first time is added to `anchors.txt`.
- `requirement`: words in single quotes stand on the screen or on the face of a control. Where the original shows a name of a maker, a product or a unit, the row already has ours; `words.tsv` says which is which.
- `gear`: `std`, or `opt: <device>` for what exists only with that device.
- `basis`: `sourced` when the original says or shows it, `derived` when it follows from what it says, `assumed` when it was chosen. A row takes the weakest of its parts. Each row that is not `sourced` has its reason in `reasons.tsv`.
- `level`: `high`, `medium` or `low`. It decides how much evidence a row needs and is provisional; it is not a software level.

## What is here

The rows are written part by part. Here are the displays, the controllers, their controls, the softkeys with all their levels, the first screens and the panes: of chapter 1 of 02537-03a the two headings about the system and its controls, and of the third power-on with the alignment, the normal operation, the reversion, the failure of a touchscreen controller and the annunciations.

The two tables of softkeys say which level a softkey stands on, and in which order, but not at which place below the screen. Pictures show places: of the two top levels, and figure 6-111 of one lower level, where the softkeys follow each other from the first place on and `Back` comes after them (SYS-305). The rows of the other levels give the order alone.

Some softkeys and choices are without the mark of an option although a device behind them is one. `Data Link Settings`, `Data Link`, `Weather Legend` and `METAR` serve every supplier of weather, each of which is a different option, and a row can name one device only. The names of the suppliers and `ADF` are choices of a softkey that is always there. For none of them does the original say that it is missing without its device.

Not yet here from the same places:

- the units behind the displays: audio, radios, sensors, servos, radar, data links
- softkeys that only a later chapter names: two for the air data computers, and more for the radar
- the autopilot controller, which has a chapter of its own
- what the attitude and heading unit does when an input fails, and the receivers for satellite navigation

Of the other chapters only the places that the rows cite have been read: the setting and the units of the altimeter, the reference angle of the flight path and the gyro modes, in the third the display of the crew alerts and the reversion, and the page of figure 6-111.

Where the original is not at one with itself, or leaves something open:

- `CAS Up` and `CAS Dn` on a flight display: table 1-1 has them on its first level. The third chapter says and shows that in reversion `CAS` leads to them; SYS-188 follows it. The picture of the first level in reversion, figure 1-23, is too coarse to read every label.
- `Split` in the button bar: figure 1-7 names it, table 1-4 does not, and nothing says what it does.
- `FPA`: the table of Split Mode has the choices `Auto`, `On` and `Off`, the table of Full Mode none, and chapter 2 has `Off`, `Manual` and `Auto` without naming a mode. SYS-303 takes those of chapter 2 for Full Mode, SYS-259 keeps those of the table for Split Mode.
- The level of the radar in Split Mode has seven softkeys (SYS-237), as many as there are places (SYS-016), yet every level below the top has `Back` (SYS-024). Where `Back` stands then is not said.
- `DG` has `Sync` in the table of Full Mode, `Slave` in that of Split Mode and in chapter 2. Chapter 2 also has other names for `HDG Sync` and `TRK Sync`. The rows follow the tables.
- The page of figure 6-111 calls the second choice of `Display` `Map`, the tables call it `Ground`, and it lists other choices for `WX Overlay`. The rows follow the tables.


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

### Modes of the displays

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-180 | 02537-03a#s1-3-normal-operation | Full Mode of a flight display: the instruments and their softkeys have the whole screen. | std | sourced | high |
| SYS-181 | 02537-03a#s1-3-normal-operation, 02537-03a#fig-1-16 | Split Mode of a flight display: the instruments are narrower and one pane stands on the outer side, at the left on the left display and at the right on the right one. | std | sourced | high |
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

## Options

### ADS-B reception

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-194 | 02537-03a#s1-2-setup-screen | 'ADS-B Status' leads to the state of ADS-B reception. | opt: ADS-B reception | sourced | low |

### Attitude and heading unit with gyro mode

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-291 | 02537-03a#tab-1-1, 02537-03a#s2-5-directional-gyro-dg-modes | Full Mode, level of 'Sensors', before 'ATT/HDG Settings': 'HDG Mode'. | opt: attitude and heading unit with gyro mode | sourced | medium |
| SYS-292 | 02537-03a#tab-1-1, 02537-03a#s2-5-directional-gyro-dg-modes | Full Mode, level of 'HDG Mode': 'DG', 'HDG-', 'HDG+', 'Sync To'. | opt: attitude and heading unit with gyro mode | derived | medium |
| SYS-293 | 02537-03a#tab-1-1 | Full Mode, level of 'Sync To': 'HDG Sync', 'TRK Sync'. | opt: attitude and heading unit with gyro mode | sourced | medium |
| SYS-294 | 02537-03a#tab-1-3, 02537-03a#s2-5-directional-gyro-dg-modes | Split Mode, level of 'Sensors', before 'ATT/HDG Settings': 'HDG Mode'. | opt: attitude and heading unit with gyro mode | sourced | medium |
| SYS-295 | 02537-03a#tab-1-3, 02537-03a#s2-5-directional-gyro-dg-modes | Split Mode, level of 'HDG Mode': 'DG', 'HDG-', 'HDG+', 'Sync To'. | opt: attitude and heading unit with gyro mode | derived | medium |
| SYS-296 | 02537-03a#tab-1-3 | Split Mode, level of 'Sync To': 'HDG Sync', 'TRK Sync'. | opt: attitude and heading unit with gyro mode | sourced | medium |
| SYS-297 | 02537-03a#tab-1-1 | Full Mode, 'DG' chooses whether the heading follows the magnetometer: 'Sync', 'Free'. | opt: attitude and heading unit with gyro mode | sourced | high |
| SYS-298 | 02537-03a#tab-1-3 | Split Mode, 'DG' chooses whether the heading follows the magnetometer: 'Slave', 'Free'. | opt: attitude and heading unit with gyro mode | sourced | high |
| SYS-299 | 02537-03a#tab-1-1, 02537-03a#tab-1-3, 02537-03a#s2-5-directional-gyro-dg-modes | 'HDG-' turns the heading to the left and 'HDG+' to the right, but only while 'DG' is at 'Free'. | opt: attitude and heading unit with gyro mode | sourced | medium |
| SYS-300 | 02537-03a#tab-1-1, 02537-03a#tab-1-3 | 'HDG Sync' makes the heading equal to the selected one, 'TRK Sync' to the present track. | opt: attitude and heading unit with gyro mode | sourced | medium |

### Company data link

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-195 | 02537-03a#tab-1-4 | 'ACARS' opens the list of company messages. | opt: company data link | sourced | medium |
| SYS-196 | 02537-03a#s1-2-weather-selection-screen | 'Weather Selection' has 'ACARS Settings', which leads to the settings of the weather from that source. | opt: company data link | sourced | medium |
| SYS-197 | 02537-03a#s1-2-services-screen | 'Services' has 'ACARS' at the first place of the second row. | opt: company data link | sourced | medium |

### Lightning detector

| id | source | requirement | gear | basis | level |
|---|---|---|---|---|---|
| SYS-198 | 02537-03a#s1-2-weather-selection-screen | 'Weather Selection' has 'Lightning Detector'. | opt: lightning detector | sourced | medium |
| SYS-282 | 02537-03a#tab-1-1 | Full Mode, level of 'PFD Map Settings', after 'Traffic': 'Lightning Detector'. It switches the strokes on the map on and off. | opt: lightning detector | sourced | medium |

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
