# Rectangular pocket

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-004 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | e416f69c1392783a3f6db64a42b4cfca82dd08d1cbca69aea3a45c41c01ad6da |

A pocket cut by a box tool: every pocket face carries the tool face that produced it, and the
target's top face keeps its name with the added inner loop. All counts are hand-checkable on the
planar topology.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
box F002 size=(20,20,10) at=(40,20,20)
subtract F003 target=F001 tool=F002 keep=no
```

## Expected topology and names

```text
bodies = 1
faces = 11
edges = 24
vertices = 16
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F001:z-max planar
face F003:cut(F002:x-min) planar
face F003:cut(F002:x-max) planar
face F003:cut(F002:y-min) planar
face F003:cut(F002:y-max) planar
face F003:cut(F002:z-min) planar
volume = 176000 mm^3 tolerance = 0.01
```
