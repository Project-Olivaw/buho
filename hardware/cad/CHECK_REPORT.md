# Check report

Written by `check.py`. Do not edit. Calculated from the CAD; nothing here was measured on a real robot.

## Size

- 93 x 87 mm on the desk (limit 95), 123 mm high (limit 150).

## Collisions

- 103 parts, every pair whose boxes touch, limit 1.0 mm3. Pitch in 11 steps from -20 to 30, yaw in 9 steps from -80 to 80 degrees.
- The head never comes lower than 54.7 mm; the base ends at 43.0 mm, so head and base cannot meet at any yaw.
- First contact when pitch is driven past its limits: at beyond -60 degrees down and beyond 70 degrees up.
- Wire grommet and the end of its slot: free at 83 degrees (0.0 mm3), blocked at 87 (22 mm3).
- No overlaps.

## Head balance

- Head: 116 g with displays, servo and 14 g of trim coins. Limit 120 g.
- Its centre of mass is -0.4 mm in front of the pitch axis, +1.3 mm above it, +1.6 mm to the left: 1.4 mm from the axis, limit 2.0 mm.
- Without the coins it is +2.9 mm in front and +1.6 mm above.
- So the head pulls with at most 1.59 N mm. An MG90S gives about 180 N mm at 5 V (datasheet), and its gears hold more than this with the power off.

## Standing

- with ballast: 375 g, centre of mass 42 mm high, 3.3 mm off the middle. Tipping margin at 900 deg/s2: 158 times; turning on the desk at the same acceleration: 25 times (friction 0.35 [measure]); a finger at the brows tips it with 1.2 N.
- without ballast: 275 g, centre of mass 52 mm high, 1.1 mm off the middle. Tipping margin at 900 deg/s2: 123 times; turning on the desk at the same acceleration: 18 times (friction 0.35 [measure]); a finger at the brows tips it with 1.0 N.

## Walls

Thinnest place that is larger than a chamfer's edge (1st percentile of 3000 rays); wanted 1.6 mm.

| Part | 1 % is thinner than (mm) | Share under the limit |
| --- | --- | --- |
| arm_left | 2.60 | 0.3 % |
| arm_right | 2.60 | 0.5 % |
| beak | 1.00 | 38.3 % |
| board_clamp | 1.31 | 3.1 % |
| bottom_plate | 1.25 | 1.6 % |
| breast | 0.41 | 1.2 % |
| brow_left | 1.75 | 0.4 % |
| brow_right | 1.75 | 0.4 % |
| crown | 1.30 | 5.3 % |
| ear_cap | 1.60 | 0.0 % |
| ear_disc | 2.00 | 0.0 % |
| eye_frame | 1.00 | 6.2 % |
| feather_1 | 0.81 | 3.9 % |
| feather_2 | 0.81 | 6.9 % |
| feather_3 | 0.81 | 3.1 % |
| foot_ring | 1.00 | 4.5 % |
| grommet | 1.17 | 30.2 % |
| iris | 1.36 | 10.6 % |
| jaw | 1.80 | 0.0 % |
| mask | 1.25 | 2.7 % |
| name_plate | 0.71 | 4.1 % |
| retainer | 2.00 | 0.0 % |
| shell | 1.80 | 0.5 % |
| skull | 1.68 | 0.7 % |
| slide_ring | 1.20 | 83.8 % |
| toe | 1.80 | 0.0 % |
| tuft_left | 1.32 | 2.3 % |
| tuft_right | 1.33 | 1.9 % |
| turntable | 2.24 | 0.5 % |

## Result

- Everything inside its limits.
