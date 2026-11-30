# L-block by union

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-003 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | ca5649bb31bb911e5f394c6a09f2335356a1d8b91914670a704240ffe3483a26 |

Two boxes that share a corner form an L-block. The four boundary faces where the boxes overlap
coplanarly are merged into one face each, and every merge records both source names. The remaining
four faces keep their names after trimming.

## Model script

```text
units mm
box F001 size=(100,30,20) at=(0,0,0)
box F002 size=(30,60,20) at=(0,0,0)
union F003 targets=F001,F002
```

## Expected topology and names

```text
bodies = 1
faces = 8
edges = 18
vertices = 12
face F001:x-max planar
face F001:y-max planar
face F002:x-max planar
face F002:y-max planar
face F003:merge(F001:x-min,F002:x-min) planar
face F003:merge(F001:y-min,F002:y-min) planar
face F003:merge(F001:z-min,F002:z-min) planar
face F003:merge(F001:z-max,F002:z-max) planar
volume = 78000 mm^3 tolerance = 0.01
```
