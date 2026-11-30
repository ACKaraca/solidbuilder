# Box intersection

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-006 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | 1a418ad64945e31c098a6ade11adb1ec9422a90249d52f97d6cf44fd59c7afb5 |

The common volume of two overlapping boxes is a 20 mm cube. Each of its faces is a trimmed copy of
one source face and keeps that source name.

## Model script

```text
units mm
box F001 size=(40,40,40) at=(0,0,0)
box F002 size=(40,40,40) at=(20,20,20)
intersect F003 targets=F001,F002
```

## Expected topology and names

```text
bodies = 1
faces = 6
edges = 12
vertices = 8
face F001:x-max planar
face F001:y-max planar
face F001:z-max planar
face F002:x-min planar
face F002:y-min planar
face F002:z-min planar
volume = 8000 mm^3 tolerance = 0.01
```
