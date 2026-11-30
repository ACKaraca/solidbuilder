# Fillet radius edit

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-008 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | 2a76cfbb2575b635f3c1c1346c4b78b2c499e2c74c9580cb25a394a61fa843c1 |

A single fillet on one top edge keeps its name when its radius grows from 3 to 5 mm. Because the
fillet runs the full edge and meets no other fillet, the removed volume is exact: the box volume
minus `r^2 - pi*r^2/4` per millimetre of edge length.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
fillet F002 body=F001 edge=(F001:z-max,F001:y-max) radius=3
```

## Scripted upstream edit

```text
edit F002 radius=5
```

## Expected topology and names

```text
bodies = 1
faces = 7
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F001:z-max planar
face F002:blend(F001:z-max,F001:y-max) cylindrical
volume = 179463.50 mm^3 tolerance = 0.01
```
