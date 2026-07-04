# Phase 3 — Real-world tuning

**Goal**: robot reliably follows a physical track without losing the line.
Tuning session logs become the reference for future PID decisions.

**Exit criterion**: robot completes a 5 m lap of a basic track within a
target time and with ≤ zero "lost-line" recoveries; the session is logged to
a CSV with the corresponding PID gains so we can replay each tuning step.

## Tasks

### Track
- [ ] Print/paint a test track on paper or matte PVC: straight + 90° curve +
      S-curve + zigzag. White background, 18 mm black line.
- [ ] Optional: build a few short track fixtures to swap quickly.

### Calibration
- [ ] Practice the calibration dance (manual or scripted) until it reliably
      spans all sensors; persist to NVS.
- [ ] Add dynamic recalibration: low-pass update of min/max during a run to
      fight IR sensor drift from ambient light.

### Control
- [ ] Run a Kp sweep at fixed base speed, log each lap.
- [ ] Run a Kd sweep, log each lap.
- [ ] Settle on a "MVP tune" that survives the standard track.
- [ ] Add a lost-line search pattern: small weave + slow forward nudge.

### Telemetry
- [ ] Bump telemetry rate to 50 Hz during tuning.
- [ ] Disable when not needed (button in the UI) to save Wi-Fi.
- [ ] Make sure the CSV captures lap boundaries.

### UX
- [ ] Station UI: a "live lap timer" + "lap counter".
- [ ] Station UI: a "tune history" sidebar (snapshot gains + replays CSV).
- [ ] OLED on the robot (optional): show state + error + battery.

### New files this phase

- `docs/control/tuning-logbook.md` (per-session notes)
- `station/static/pid-history.html` (history sidebar)

## Next

[Phase 4 — Contest-grade](phase-4.md).