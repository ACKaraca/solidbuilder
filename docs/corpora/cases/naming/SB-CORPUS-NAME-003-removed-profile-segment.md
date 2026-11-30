# Removed profile segment

| Row | Value |
|---|---|
| id | SB-CORPUS-NAME-003 |
| corpus | upstream-edit-naming |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | a234512d798e7d9c5e28066255ab8362901accd28ac520fd8a9a2abdbfaf3c65 |

The rectangle profile of an extrusion becomes a triangle. The segments that map by coincident
geometry keep their faces and names; the removed segments disappear with their faces, and the
reference to such a face is reported broken, never silently reattached. The new closing segment
takes the next unused segment number, S5.

## Model script

```text
units mm
profile P1 points=(0,0),(100,0),(100,60),(0,60)
extrude F001 profile=P1 distance=30 axis=+z at=(0,0,0)
```

## References

```text
reference R1 face F001:side(P1:S1) pick=(50,0,15)
reference R2 face F001:side(P1:S3) pick=(50,60,15)
reference R3 face F001:cap-end pick=(50,30,30)
```

## Scripted upstream edit

```text
edit P1 points=(0,0),(100,0),(100,60)
```

## Expected

```text
faces = 5
face F001:side(P1:S1) planar
face F001:side(P1:S2) planar
face F001:side(P1:S5) planar
face F001:cap-start planar
face F001:cap-end planar
resolve R1 exact F001:side(P1:S1)
broken R2 missing
resolve R3 exact F001:cap-end
```
