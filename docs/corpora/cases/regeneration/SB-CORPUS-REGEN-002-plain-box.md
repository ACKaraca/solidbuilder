# Plain box

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-002 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | 50e8887ebda4506923602593ad2d21075320bc5ea03e025b2278e7a47ee9f199 |

The baseline: one primitive, its full name set, exact counts and an exact volume.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
```

## Expected topology and names

```text
bodies = 1
faces = 6
edges = 12
vertices = 8
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F001:z-max planar
volume = 180000 mm^3 tolerance = 0.01
```
