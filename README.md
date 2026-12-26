# Sim5000

A simulated integrated flight deck for a business jet, in Rust, on the shared
[avionics-core](https://github.com/luofang34/avionics-core).

**In development, and for simulation only.** It is not approved for flight, navigation or training credit,
and must not be used for them. So far there are the checks that every change has to pass
and the first of the requirements. The navigation, the autopilot and the other parts that flight decks share come from the core.

## Check a change

```bash
scripts/ci.sh
```

It needs stable Rust with the target `thumbv7em-none-eabihf`, `cargo-deny`, `cargo-nextest` and `jq`,
and on Windows Git Bash.
The first run fetches and builds the check programs that `scripts/tool.sh` names. `scripts/coverage.sh`
records the coverage of the pure logic.

## Where things are

- `crates/`: the product. `sim5000-avionics` is its logic, `sim5000` draws its screens as scenes.
  `scripts/layers.tsv` says which crate may stand on which.
- `adapters/`: what joins the deck to a host. `sim5000-simulate` puts it into the cockpit that the simulator
  draws, so far with the two flight displays and the engine indications on the multi-function display.
- `requirements/`: one row for each behaviour, with the place in the original that asks for it. A test names
  the rows it proves: `/// [3: SYS-001]`.
- `tools/`: what only the checks use.
- `scripts/tool.sh`: the one place that says from which revision the check programs of all flight decks come.

## Licence

Copyright (C) 2026 Fang Luo. AGPL-3.0-or-later, see [LICENSE](LICENSE). It comes without any warranty.
