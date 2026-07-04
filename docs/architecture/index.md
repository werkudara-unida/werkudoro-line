# Architecture overview

Three runtime participants plus two development sims.

```mermaid
flowchart LR
  subgraph Robot["Robot (ESP32-S3, firmware C++)"]
    SENSORS["IR array<br/>sensors.cpp"]
    CTL["PID<br/>control.cpp"]
    MOT["TB6612<br/>motor.cpp"]
    FSM["FSM<br/>state.cpp"]
    COMMS["UDP comms<br/>comms.cpp"]
  end
  subgraph Station["Base station (Rust, axum)"]
    UDP_RX["UDP listener"]
    WS_B["Broadcast bus"]
    HTTP["HTTP + WebSocket<br/>server.rs"]
    LOGS["CSV logger"]
    CFG_OUT["Config sender"]
  end
  subgraph SimA["Wokwi (browser/VS Code)"]
    WOK["Firmware sim"]
  end
  subgraph SimB["Webots (physics)"]
    WEB["Rust controller"]
  end

  SENSORS --> CTL
  CTL     --> MOT
  FSM     --> CTL
  FSM     --> COMMS
  COMMS    -- "TelemetryFrame"    --> UDP_RX
  CFG_OUT  -- "ConfigFrame"       --> COMMS
  UDP_RX --> WS_B
  WS_B    --> HTTP
  UDP_RX --> LOGS
  WOK -.orses.-> Robot
  WEB  -.orses.-> Robot
```

## Participants

1. **Robot**: ESP32-S3 running C++ firmware. Reads an IR sensor array,
   computes a PID steering decision, drives two DC motors via a TB6612FNG
   bridge, and talks UDP with the station.
2. **Base station**: Rust binary (`station` crate) running on a
   Raspberry Pi 4 (or any laptop). Serves a dashboard over HTTP/WebSocket
   and pipes incoming telemetry into CSV logs.
3. **Sims**: optional, run on your dev laptop. They *replace* the physical
   robot for development purposes.

## Pulse: one control step (~100 µs on a 240 MHz ESP32-S3)

```
loop {
  sensors::tick()    -> analogRead*5, update g_raw[]
  control::tick()    -> error = pos(g_raw) ; turn = PID(error)
                        motor::drive(base, turn)
  comms::tick()      -> if (now - last_telem) > 1/rate:
                          comms::publish_telemetry(...)
  fsm::tick()        -> check transitions
}
```

## Talking between robot and station

The wire format is defined in the [`protocol`](https://github.com/<owner>/werkudoro-line/tree/main/protocol)
Rust crate. Read [the spec](../reference/protocol.md) for byte layout;
the firmware's C++ side mirrors the Rust types by hand.

## Where to go deeper

- [Firmware modules](firmware.md)
- [Station modules](station.md)
- [Protocol stack](protocol.md)
- [Robot FSM](fsm.md)