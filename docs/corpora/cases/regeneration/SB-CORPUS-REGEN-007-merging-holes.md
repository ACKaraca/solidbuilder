# Merging holes

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-007 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | 2eb672b0a19b612b80e452c799f2bed9c5694757b84042c3735e51446538038b |

Two disjoint holes grow until they merge into one peanut-shaped pocket. The merged side remains two
cylindrical patches that keep their individual names, and no face count changes: the block faces
stay six, the hole walls stay two.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
cylinder F002 radius=8 height=40 axis=+z at=(30,30,-5)
subtract F003 target=F001 tool=F002 keep=no
cylinder F004 radius=8 height=40 axis=+z at=(70,30,-5)
subtract F005 target=F001 tool=F004 keep=no
```

## Scripted upstream edit

```text
edit F002 radius=25
```

## Expected topology and names

```text
bodies = 1
faces = 8
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F001:z-max planar
face F003:cut(F002:side) cylindrical
face F005:cut(F004:side) cylindrical
```
