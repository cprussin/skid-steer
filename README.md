# Skid steer

Firmware for an ESP32 mini skid steer driven by a DualShock 4.

## Flash it

No checkout needed. Linux on x86_64 only:

```sh
nix run 'github:cprussin/skid-steer#flash'
```

- The first run downloads ESP-IDF, so it takes several minutes.
- Pick a port with `-- --port /dev/ttyUSB1`.
- See the serial log with `nix run 'github:cprussin/skid-steer#monitor'`.

## Drive it

Hold Share and PS until the light bar flashes to pair.

| Control                     | Action                         |
| --------------------------- | ------------------------------ |
| Left stick                  | Drive and turn                 |
| Right stick, up and down    | Raise and lower the arm        |
| Right stick, left and right | Scoop and dump with the bucket |
| R2, L2                      | Close and open the claw        |
| Triangle                    | Lights on or off               |
| D-pad, up and down          | Lights brighter or dimmer      |
| Light bar                   | Battery, from green to red     |

Sticks and triggers set the speed: the further they travel, the faster it moves.

At power-on the arm lowers, then lifts a little, then the bucket and claw move to
their starting angles. It takes 1.5 seconds. Moving the arm ends it early.

When the controller disconnects or goes silent for 250 ms, the tracks and lights
turn off, the arm brakes, and the bucket and claw hold still.
If the control loop hangs, the watchdog resets the chip.

## Layout

- `packages/control`: the control logic. Pure Rust, tested on any machine.
- `packages/firmware`: the Rust control loop, and the ESP-IDF project in
  `esp-idf/` that connects it to the hardware and
  [Bluepad32](https://github.com/ricardoquesada/bluepad32).
- `packages/*_controller_paired_mac`: tools for a controller plugged in over
  USB.
- `prints`: the printed parts.

## Develop it

```sh
nix develop          # or direnv
cli test rust        # also: c, nix, repo
cli fix rust format
nix build .#firmware
```
