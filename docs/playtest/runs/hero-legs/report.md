# The legs by direction (2026-12-04)

The fault: `mmo-zone.ts` fed a humanoid's legs `atan2(stepX, stepZ) - yaw`. A figure at `yaw` faces
`(-sin yaw, cos yaw)`, so the way is `atan2(stepX, stepZ) + yaw` (`wayOfStep`, `gait.ts`).

Angle fed to the legs by a hero running free and facing its run (the default view, north up), in degrees:

| Keys       | W | S | A   | D   | W+D | W+A | S+D | S+A |
| ---------- | - | - | --- | --- | --- | --- | --- | --- |
| before     | 0 | 0 | 180 | 180 | -90 | 90  | 90  | -90 |
| after      | 0 | 0 | 0   | 0   | 0   | 0   | 0   | 0   |

Measured in the page with a temporary hook, on the Warden before and on all five classes after.

Method: a temporary e2e flow (not committed) on a local debug stack, Windows 11, headless Chrome; each picture is ten
crops of the game canvas, one every 75 ms, read left to right, top then bottom.

- [right.jpg](right.jpg), [left.jpg](left.jpg), [up-right.jpg](up-right.jpg): the Warden before and after.
- [held-straight.jpg](held-straight.jpg), [held-diagonal.jpg](held-diagonal.jpg): after, with a temporary hook holding
  the facing towards the camera while the hero runs eight ways, so the heading is the way against the facing.
