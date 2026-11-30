# Split without pick

| Row | Value |
|---|---|
| id | SB-CORPUS-NAME-005 |
| corpus | upstream-edit-naming |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | 1ba5d475f6805687adb4213fad86e5b3e5e17eb9c5cea7282931ff8335a4b41e |

A notch in the side face grows to full height and splits the face. The reference without a pick
location addresses the face as a whole, so both pieces match and the reference is reported broken as
ambiguous; the reference with a pick resolves to the piece containing the pick. Neither is ever
resolved to a wrong piece.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
box F002 size=(20,20,12) at=(40,-5,10)
subtract F003 target=F001 tool=F002 keep=no
```

## References

```text
reference R1 face F001:y-min
reference R2 face F001:y-min pick=(20,0,15)
```

## Scripted upstream edit

```text
edit F002 size=(20,20,30) at=(40,-5,0)
```

## Expected

```text
face F001:y-min/1 planar
face F001:y-min/2 planar
broken R1 ambiguous
resolve R2 history F001:y-min/1
```
