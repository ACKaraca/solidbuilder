# Sketching

This document specifies how SolidBuilder represents, solves, diagnoses and projects sketches: the
constraint vocabulary and its classification, the solve pipeline, the semantics of a rejected
constraint, the draft behavior of automatic dimensioning, the requirements contributed to
`arc-solve`, and the measurement scenario behind the 200-entity drag budget. User-facing behavior is
in [sketching and reference geometry](../product/capabilities/02-sketching-and-reference-geometry.md);
the objects and their invariants are in the [domain model](domain-model.md).

## Boundary

A sketch is a document object; solving is `arc-solve`'s work. The boundary is the same one
[arc-solve](https://github.com/ACKaraca/arc-core/blob/main/docs/crates/arc-solve.md) draws in its own
specification, restated here for the sketch case:

| Concern | Owner | Note |
|---|---|---|
| Sketch, entity, constraint and dimension objects; placement; profiles; projected entities; blocks | `solidbuilder-model` | Typed objects in the `arc-doc` store, changed only by commands in transactions |
| Mapping sketch geometry to solver entities and constraints | `solidbuilder-model` | One solver system per sketch, rebuilt from the sketch on each solve |
| Decomposition, numeric core, branch stability, degrees of freedom, conflict and redundancy diagnosis, drag solving | `arc-solve` | `solidbuilder-model` never iterates a numeric solve of its own |
| Constraint inference while drawing; near-miss detection; automatic dimensioning proposals | `solidbuilder-model` over `solidbuilder-commands` | Uses `arc-solve`'s "would this over-constrain" query, not its own rank estimate |
| Dimension expressions and parameter scopes | `arc-solve` expression engine | A dimension is an expression with units, like any other parameter |
| Sketch tools, snapping, display of solve state | `solidbuilder-ui` | Presentation only; the document is already solved |
| Projection of model geometry into a sketch | `arc-brep` curves through `solidbuilder-model` | Projected entities are derived geometry with persistent references |

The product never does the following:

- It never carries a second solver, a fallback numeric loop or a tolerance-driven retry around
  `arc-solve`; a sketch that the solver cannot solve is reported, not approximated.
- It never picks a mathematical tolerance as a literal in sketch code. Coincidence, tangency and
  conflict decisions use tolerances scaled to the sketch extent and supplied to the solver
  ([geometry kernel](geometry-kernel.md)).
- It never drops, rewrites or reorders a constraint to make a sketch solvable. Every reported
  conflict keeps all constraints in place.
- It never applies a constraint that the solver rejected. Rejection is atomic: no transaction opens,
  so the journal, the revision and the undo stack are untouched.

## Sketch state

| State | Kind | Meaning |
|---|---|---|
| Authored geometry | Stored | Entity parameters as the last accepted solve left them |
| Constraints and dimensions | Stored | Active, suppressed, or marked redundant; each with a stable ID |
| Placement | Stored | Plane or face persistent reference, or a 3D placement, plus a local frame |
| Solve state | Derived, cached per revision | Under-constrained, fully constrained, over-constrained (rejected), failed |
| Degree-of-freedom report | Derived, cached per revision | Per entity, the directions in which it can still move |
| Profiles | Derived, cached per revision | Closed regions of non-construction entities and their persistent references |
| Projected curves | Derived, cached per revision | Shape computed from their source reference at the current revision |
| Display data | Derived, not authoritative | Glyphs, highlight state, hovered region |

Solve state is reported, never authored: a command cannot set a sketch to "fully constrained". The
state is recomputed from the constraint set after every accepted solve, and it is shown in the status
bar and the model tree (SB-SKETCH-033). A sketch whose derived state is stale for the current
revision reports *out of date* like any other entry of the [feature history](feature-history.md).

## Constraint vocabulary

### Classification

Every constraint carries these attributes; the classification is what makes the vocabulary complete
and gives each kind one place in the solver mapping.

| Axis | Values | Meaning |
|---|---|---|
| Domain | Geometric relation, dimension | A relation removes degrees of freedom or holds a value; a dimension binds a measurement to an expression |
| Source | Explicit, inferred, derived, projected | Typed by the user, inferred while drawing (SB-SKETCH-025), produced by a pattern, mirror or offset relation, or attached to projected geometry |
| Arity | Unary, binary, n-ary | One entity (fixed, horizontal), two (parallel, tangent), or several (symmetric about a line, three-point tangency) |
| Effect | Grounding, incidence, direction, size, symmetry | What the constraint removes: placement, contact, orientation, length or angle, or mirrored duplication |
| State | Active, suppressed, redundant, rejected | Suppressed constraints keep their IDs; redundant ones stay applied and flagged; rejected ones never enter the document |

Explicit, inferred and derived constraints are the same kind of object. A constraint inferred while
drawing is not hidden bookkeeping: it appears as a glyph, is listed with the entity, and can be
selected and deleted individually (SB-SKETCH-024). There are no invisible constraints and no hidden
"already horizontal" flags on geometry.

### Geometric relations

| Constraint | Applies to | Effect | Solver kind |
|---|---|---|---|
| Coincident | Two points; a point and any curve | Same location, or incidence with a curve | Coincident, point on curve |
| Collinear | Two lines | One infinite line | Collinear (translated from parallel plus point-on-line) |
| Concentric | Two circles, arcs or ellipses | Shared center | Concentric |
| Midpoint | A point and a line, arc or spline | Point at the midpoint | Midpoint |
| Fixed | Any entity or point | No degree of freedom of its own | Fixed |
| Parallel | Two lines; a line and a sketch axis | Equal direction | Parallel |
| Perpendicular | Two lines | Right angle | Perpendicular |
| Horizontal | A line, or two points | Alignment with the sketch X axis | Horizontal |
| Vertical | A line, or two points | Alignment with the sketch Y axis | Vertical |
| Tangent | Line and curve; two curves; with a side | One contact point on a chosen side | Tangent with side |
| Smooth | Two curves sharing an end; spline ends | Tangent continuity, with curvature continuity where the solver supports it | Smooth, spline end continuity |
| Symmetric | Two entities about a line or centerline; two points about a center | Mirrored placement | Symmetric |
| Equal | Two lines; two curves with a radius | Equal length or equal radius | Equal |
| Point on curve | A point and any curve | Incidence without merging parameters | Point on curve |
| Curvature at end | A spline end and a curve | Curvature continuity, for surfacing-quality profiles | Spline end continuity |
| Offset relation | Two chains or loops | Constant distance with sharp or rounded corners | Derived: chain of tangent, parallel and distance relations |

### Dimensions

| Dimension | Measures | Notes |
|---|---|---|
| Linear distance | Point to point along the sketch X or Y axis | Also offered as horizontal and vertical variants |
| Aligned distance | Point to point, or point to line, along the measured direction | The default for arbitrary directions |
| Angular | Angle between two lines, or three points | Value in degrees or radians by display setting |
| Radius | Circle, arc, slot end; major and minor radius of an ellipse | Ellipse axes are dimensioned as two radii |
| Diameter | Circle, arc, revolved-profile entity about a centerline | Centerline-driven diameter (SB-SKETCH-016) |
| Arc length | Arc, or a chain measured along its length | Solved as a path integral constraint |
| Ordinate | Distance from a chosen origin along an axis | Display form of a linear dimension set from one datum |
| Baseline | Series of distances from one baseline | Display form of a set of aligned dimensions |
| 3D distance | Two 3D points, or a point and an axis or plane | 3D sketches |
| 3D angle | Two 3D directions | 3D sketches |

Ordinate and baseline are presentation forms of linear dimensions, not separate solver kinds; the
underlying constraints are distances from the named origin references, which keeps the ordinate set
consistent when one value changes. Every dimension is driving or driven (SB-SKETCH-028). A driven
dimension publishes a reference parameter and never constrains; switching a driving dimension to
driven removes its constraint and can leave the sketch under-constrained, which the solve state
reports immediately.

### 3D sketch relations

| Constraint | Applies to | Effect |
|---|---|---|
| 3D coincident | Two 3D points; a point and a 3D curve | Shared location |
| 3D collinear | Two 3D lines | One infinite line |
| 3D parallel, perpendicular | Two 3D lines | Direction relation |
| 3D tangent | A 3D line and a 3D curve; two curves | Contact with a chosen side |
| Parallel to axis | A 3D line and a component axis or datum axis | Direction fixed along that axis |
| On face | A 3D point or curve and a planar or curved face | Incidence with the face |
| 3D symmetric | Two 3D entities about a plane or axis | Mirrored placement |

3D sketches are solved by the same system as 2D sketches. Their entity set and relations are part of
the requirement set contributed to `arc-solve` in [expectations for arc-solve](#expectations-for-arc-solve-2d);
the product does not solve them with a separate engine.

### Rules

1. A constraint's entity references stay inside one sketch. The only exceptions are a block
   instance, whose internal constraints refer to members of the block definition, and a projected
   entity, which carries a persistent reference to model geometry outside the sketch.
2. Constraint and dimension identity is permanent. Suppressing or rejecting a constraint never
   renumbers or reassigns IDs.
3. A constraint kind names exactly one solver relation. A product-level relation with no single
   solver equivalent (offset, pattern, mirror) expands into primitive relations when it is created,
   and the expansion is recorded on the relation so that editing the relation replaces its expansion
   instead of accumulating constraints.
4. Inferred constraints are added as ordinary constraints in the same transaction as the entity they
   were inferred for. Suppressing inference for one placement (a modifier key) adds none.
5. A constraint that the solve proves redundant stays applied and is marked redundant. A constraint
   that the solve proves conflicting is rejected and never stored.
6. A constraint is removed rather than reassigned. Trimming an entity keeps the constraints that
   still apply and removes the others with a notice (SB-SKETCH-018); a constraint is never moved
   onto another entity or rebuilt on a segment where its relation is no longer definable.
7. Automatic application of constraints — inference, near-miss correction and automatic dimensioning
   — produces a proposal first, and the proposal is applied as one transaction with one undo step
   (SB-SKETCH-029).

## Solving a sketch

### Pipeline

```mermaid
sequenceDiagram
  participant C as Command
  participant M as solidbuilder-model
  participant S as arc-solve
  participant D as arc-doc
  C->>M: edit entities, constraints or dimensions
  M->>M: validate references, kinds and expressions
  M->>S: build or update the sketch system
  S->>S: decompose, warm start, solve affected clusters
  S-->>M: solution, degrees of freedom, diagnostics
  M->>M: enforce branch stability, derive profiles and state
  M->>D: commit one transaction
  D-->>M: revision n+1
```

1. **Validation.** Entity and constraint references belong to one sketch and exist; kinds are
   supported for the entity kinds present; dimension expressions parse and are dimensionally valid;
   no duplicate constraint of the same kind on the same entities.
2. **System build.** Each entity becomes one or more solver entities with a stable handle; each
   active constraint becomes one solver constraint with the document constraint ID as its handle.
   Fixed entities and the fixed parts of projected entities enter with no degrees of freedom. A block
   instance enters as a cluster with its placement parameters.
3. **Solve.** The solver reuses clusters whose inputs are unchanged, starts from the previous
   solution and keeps the previous state of every entity it does not have to move.
4. **Acceptance.** A converged solution that reverses an arc direction, loop winding or tangency
   side is rejected and retried from a perturbed start (SB-SKETCH-036). If no nearby solution exists,
   the sketch reports failure and keeps the last valid geometry.
5. **Derivation.** Profile regions, the degree-of-freedom report, the solve state and the display data
   are recomputed for the new solution. A feature that consumes a profile keeps its reference if the
   region still exists with the same bounding entities; otherwise the reference is reported.
6. **Commit.** The solved entity parameters are written in the same transaction as the command that
   caused them. There is no separate journal entry for "a solve happened".

Two sketches never share a solver system; independent sketches may solve concurrently. A solve result
carries the revision it was computed from and is discarded when a newer revision exists
([overview](overview.md)).

### Dragging

A drag is a sequence of solves, not a sequence of documents. Each pointer sample sets a soft target
for the dragged entity; the solver moves it toward the target and minimizes the displacement of every
other entity. Between samples the solution is warm-started, and the intermediate results are not
journaled.

- A drag commits one transaction on release, with one undo step.
- Cancelling a drag restores the geometry and the solution at the start of the drag; no intermediate
  state is kept.
- A drag never changes the constraint set. A pointer position that the constraints forbid leaves the
  geometry at the nearest reachable position.
- While a solve is in flight, a newer pointer sample replaces the target rather than queueing another
  solve; the superseded result is discarded.
- Sketches above the interactive size solve in the background and keep the last valid state visible
  (SB-SKETCH-038); the drag then shows the last accepted solution and completes when the solve does.
- Dimension handles are dragged the same way: the handle edits the value expression, and the sketch
  re-solves for the new value instead of moving geometry directly (SB-SKETCH-023).

### The workflow W1 step 3 path

The first reference workflow requires a sketch on the XY datum plane with inferred constraints and
dimensions bound to parameters until the sketch is fully constrained. In this specification that path
is:

1. The command creates the sketch with a placement reference to the XY datum plane and a local frame
   taken from the X axis (SB-SKETCH-001).
2. Each drawn segment infers coincident, tangent, horizontal, vertical, parallel and perpendicular
   relations from the cursor and adds them as ordinary constraints (SB-SKETCH-025, SB-SKETCH-007).
3. Dimensions are placed on the profile; each value is an expression over the part's parameters
   (SB-SKETCH-026, SB-SKETCH-027). The expression engine resolves `thickness` and `hole_d` from the
   part's parameter scope.
4. The solve reports zero remaining degrees of freedom, the state shows fully constrained, and the
   profile is available to the extrude command in the same revision (SB-SKETCH-033).
5. Editing a parameter re-solves only the affected clusters and keeps the solution closest to the
   previous one; a contradictory value is reported as a conflict, not applied.

Passing the step means: one transaction produced a sketch with zero degrees of freedom, no redundant
constraint was needed to get there, the profile reference resolves in the same revision, and the edit
in the later workflow steps keeps the profile's bounding entities.

## Conflict and redundancy reporting

### Definitions

- A constraint set is **unsatisfiable** when no assignment of entity parameters satisfies every
  constraint in it within the solver tolerance.
- A **minimal conflicting set** is an unsatisfiable subset in which every proper subset is
  satisfiable. Removing any single member makes the system solvable.
- A **minimal redundant set** is a subset in which every member is implied by the others: removing
  any member does not enlarge the solution space beyond tolerance.
- A **rejected constraint** is a candidate that makes the previous satisfiable system unsatisfiable.
  It is never stored.

Minimality is a user-facing guarantee, not an implementation detail: the report names the fewest
constraints that explain the failure, so the user can fix one of them instead of hunting through the
list.

### Procedure

1. The candidate is validated like any other constraint.
2. The solver solves the active set plus the candidate. If that system is satisfiable, the candidate
   is applied and the rank check reports redundancy if the new constraint is implied.
3. If the system is unsatisfiable, the solver runs a deletion filter: it starts from the full active
   set with the candidate, confirms unsolvability, then tries to remove constraints one at a time,
   keeping a constraint only when its removal would make the system solvable again.
4. The candidate is tested first, then the active constraints from newest to oldest creation, with the
   constraint ID as the final tie-break. This order is fixed, so the same sketch yields the same set
   on every run and on every thread count.
5. The remaining set is minimal and contains the candidate. The solver returns it with the constraint
   and entity IDs, and the previous solution is left untouched.
6. The command fails with `sketch.over_constrained`, carrying the set. No transaction is opened.

### Outcomes

| Case | Reported | Document effect | Options offered |
|---|---|---|---|
| Candidate makes the system unsatisfiable | Minimal conflicting set including the candidate | Unchanged; nothing stored | Cancel; make the dimension driven; delete one listed constraint and add the candidate in one command |
| Candidate is implied by existing constraints | Minimal redundant set including the candidate | Candidate stored and marked redundant | Keep; cancel; delete the implied constraint instead |
| System already unsatisfiable when opened | Minimal conflicting set from the stored constraints | Unchanged; sketch reported failed | Repair deletes or edits one listed constraint; the sketch is never repaired silently |
| Analysis budget expires before a set is found | Undetermined with the budget and clusters involved | Unchanged; not applied | Retry with a larger analysis budget; edit the value instead |
| Candidate satisfiable but the solve does not converge | Not converged, with the best residual | Unchanged; not applied | Retry; check dimension values and tolerances |

### Contract

- The reported set contains the candidate and is minimal for the active set at that revision.
- Every reported constraint is named by ID and kind, with its entities and a reason token, so the
  editor can highlight it and a script can decide what to remove.
- The report is deterministic for a revision, and it does not depend on iteration order inside a hash
  map or on the number of solver threads.
- Conflict analysis has its own time budget, separate from the solve budget; an expired analysis
  reports *undetermined* rather than a wrong set.
- The solver never reports a satisfiable constraint as conflicting and never removes a constraint to
  reach a solution.
- Analysis is bounded: it runs on the affected clusters only, at most one solver call per constraint
  of the active set, and stops when the budget is spent.
- A rejected request leaves no trace in the document: no revision, no journal range, no undo entry.
  The editor keeps the highlight as transient UI state.

## Degrees of freedom and solve state

| State | Report | Display |
|---|---|---|
| Under-constrained | Per entity, the free directions from the rank-revealing factorization | Geometry drawn in the under-constrained color; the status bar shows the number of remaining degrees of freedom (SB-SKETCH-033) |
| Fully constrained | No free direction on any entity | Normal color; the profile is offered to consuming features |
| Over-constrained | Minimal conflicting or redundant set | The set highlighted; the candidate not applied (SB-SKETCH-035) |
| Failed | Non-convergence or a vanished branch, with the residual and clusters | Error marker; the last valid geometry stays visible in a muted style |

The degree-of-freedom overlay draws the directions in which a selected entity can still move and
lists the constraints acting on it (SB-SKETCH-034). Both views read the same report, so they cannot
disagree. The report is derived, cached per revision and never stored as authored data.

## Automatic dimensioning (draft for OQ-02)

This section drafts the behavior that [open question OQ-02](../product/open-questions.md) records as
unsettled: which rules give stable, predictable proposals without an assistant. The rule set, the
proposal contract and the measurement plan below are the material the maintainer rules on; the
thresholds stay provisional until the usability tests exist.

### Behavior contract

1. The command takes a selection of entities and optional origin references. Without a selection it
   proposes for the whole sketch; without origin references it uses the sketch placement origin and
   its axes.
2. It proposes constraints and dimensions that bring the selection to zero remaining degrees of
   freedom, and it stops there. It never proposes more than that, and it never proposes a constraint
   the solver reports as conflicting (SB-SKETCH-029).
3. Every proposal names its reason: the relation it proposes, the entities involved, the measured
   value it would carry and the tolerance that made it a candidate.
4. Proposals are previewed in the editor. Applying them submits one command, which opens one
   transaction; declining changes nothing. The preview is not a document state.
5. The command never deletes or rewrites an existing constraint. A redundant proposal is dropped from
   the list instead of being applied and flagged.
6. Driven dimensions are never proposed; dimensions carry the measured value as an expression and can
   be parameterized afterwards (SB-SKETCH-027).

### Rule order

Rules run in this order, and each rule only proposes what the earlier rules left free:

1. **Ground the selection.** Fix the entity nearest the origin references: one fixed point plus the
   orientation of one line, or a fixed circle center. A whole-entity fix is proposed only when the
   entity has no other relation to the rest of the sketch.
2. **Recognize structure.** Propose coincident, concentric, collinear, tangent, horizontal, vertical,
   parallel, perpendicular, equal, midpoint and symmetric relations for geometry that already
   satisfies them within the near-miss tolerance.
3. **Place relative to the origin.** Propose one linear or aligned distance per axis from the origin
   references to the grounded group, so the sketch cannot slide when a later feature edits it.
4. **Size the extents.** Propose the overall width and height of the selection, then the extents of
   the inner loops that are still free.
5. **Chain the remaining distances.** Propose the shortest chain of distances that removes the
   remaining translational freedom, preferring distances between entities already related by a
   relation over distances to the origin.
6. **Close angles.** Propose one angle per remaining non-orthogonal direction group.
7. **Re-check and stop.** After every proposal, ask the solver whether the candidate over-constrains
   the system; drop it if it does, and stop when the selection reports zero degrees of freedom.

Preferred relations over dimensions is deliberate: relations survive a size change, dimensions with
measured values do not express intent. The rule set therefore produces fewer dimensions than a purely
graphical dimensioning pass.

### Proposal shape

| Field | Content |
|---|---|
| Kind | Constraint kind or dimension kind |
| Entities | Entity IDs, in the order the relation expects them |
| Value | For dimensions, the measured value with its unit as an expression |
| Reason | Rule number, measured tolerance, and the geometry that triggered it |
| Order | Position in the proposal list, fixed by rule order then entity creation order |

### Near-miss correction

Before a relation is proposed, the geometry is checked against a tolerance derived from the sketch
extent. Geometry outside the tolerance is not proposed at all; geometry inside it is listed as a
near-miss correction. Applying the correction adds the exact relation, and the solve then moves the
entities by at most the tolerance that qualified them; declining leaves the geometry unchanged
(SB-SKETCH-030).

| Candidate | Test | Provisional tolerance |
|---|---|---|
| Coincident | Two endpoints or a point and a curve | 1e-4 of the sketch extent |
| Horizontal, vertical | Angle to the axis | 0.5 degrees |
| Parallel, perpendicular | Angle between directions | 0.5 degrees |
| Tangent | Gap at the closest approach, and the side | 1e-4 of the sketch extent |
| Equal | Length or radius difference | 1e-3 of the larger value |
| Symmetric | Offset of the mirrored pair about the candidate line | 1e-4 of the sketch extent |

Applying a near-miss relation moves the involved entities by at most the tolerance that qualified
them; the moved entities and their displacement are reported in the result, and the move belongs to
the same undo step as the relation. A displacement larger than the qualifying tolerance fails the
command instead of moving geometry the user did not intend.

### Measurement plan for OQ-02

The usability test that closes the open question runs on a sketch corpus with these classes: a plain
plate with a hole pattern, a symmetric bracket with a centerline, a slot and relief profile, a profile
with a spline, an imported DXF outline, and a sketch containing a block instance. For each class the
run records:

| Metric | What it shows |
|---|---|
| Proposal acceptance rate | Share of proposed items the user keeps |
| Sketches reaching zero degrees of freedom | Whether the rule set completes the job |
| Manual edits after applying | Cost of an incomplete proposal |
| Near-miss false positives | Relations proposed for geometry the reviewer did not intend |
| Second-run stability | Same proposals on the same geometry after an unrelated edit |
| Proposals per sketch against the minimum | Whether the rule set is economical |

Provisional targets, to be confirmed or replaced by the ruling: at least 80 percent of proposed items
accepted, at least 90 percent of sketches fully constrained in one application, no geometry moved
beyond the qualifying tolerance, and no more than 1.5 times the size of a minimal fully constraining
set. The maintainer records the ruling; this document then states the accepted rule set and drops the
provisional wording.

## Projected and derived geometry

A projected entity stores its source as a persistent reference, its projection mode and an
associativity flag (SB-SKETCH-042). Its shape is derived at every revision; its identity and its
constraint attachments are stored.

| Projection | Source | Mode | Updates |
|---|---|---|---|
| Project edges, vertices or faces | Model or another sketch | Normal to the sketch plane | When the source moves |
| Intersection curve | Bodies or faces selected | Section at the sketch plane | When the model changes (SB-SKETCH-044) |
| Silhouette and cut edges | Bodies seen along the sketch normal | Outline projection | When the model or the view direction changes (SB-SKETCH-046) |
| Curve on a face | Face at a U or V parameter or a picked point | Isoparametric curve | With the face (SB-SKETCH-017) |
| Project to surface | Sketch curve onto a face | Along the normal, along a vector, or closest point | With the surface (SB-SKETCH-045) |
| Flat pattern include | Sheet metal flat pattern | Normal to the flat pattern | With the flat pattern (SB-SKETCH-047) |

Rules:

1. A projected entity has no degrees of freedom of its own. It is an input to the solve, not a free
   variable; a constraint attached to it must be satisfied by moving the free entities.
2. An associative projection updates through the [persistent reference](feature-history.md) rules of
   the feature history: exact name, then name history, then an accepted signature match. A source
   edit that moves the geometry moves the projected curve at the next solve.
3. A projection whose source reference breaks is flagged broken, keeps its last valid shape and is
   listed in the health list. It is never reattached to another edge or face without a user action,
   and the sketch that contains it reports the broken reference instead of a silent shape change.
4. A non-associative projection is frozen at the shape it had when the flag was cleared
   (SB-SKETCH-043). Freezing is a command with an undo step; the reference is kept for display and can
   be re-linked.
5. A projected entity that becomes fixed by its source can make existing constraints unsatisfiable.
   That is reported as a conflict in the projected group, not repaired by dropping a constraint.
6. Projected entities are non-construction entities and form profiles, which is how a sketch on a
   face caps a boss; profile references name the projection sources as their bounding entities.
7. Projection is derived data: it never stores its own copy of model geometry, and a stale projection
   is discarded with its revision.

Profiles follow the same rule: the closed region set is derived on every solve, a feature consumes a
region through a persistent reference built from its bounding entities (SB-SKETCH-041), and a region
that no longer exists is reported. Selecting all profiles stores the selection rule, not the region
list, so a sketch that gains a region later extends the feature (SB-SKETCH-040).

## Expectations for arc-solve 2D

This table is the requirement set SolidBuilder contributes to
[`arc-solve`](https://github.com/ACKaraca/arc-core/blob/main/docs/crates/arc-solve.md) for 2D and 3D
sketches. It is a contribution, not a change: `arc-core` decides its own specification through its
own process ([ADR 0004](../adr/0004-one-assembly-solver.md) uses the same route for assembly
solving). The "Status" column says whether `arc-solve`'s current specification already covers the
requirement.

| Requirement | Expected from `arc-solve` | Status |
|---|---|---|
| Stable handles | Add and remove entities and constraints by opaque ID; never renumber; no global state; one system per sketch, many systems alive at once | Partly specified in the key-concepts table |
| Entity coverage | Point, line, arc, circle, ellipse, conic and spline with fit and control points, plus a construction flag | Conic is missing from the entity list; contributed |
| Fixed curves | An entity whose shape is an input, with no degrees of freedom, for projected geometry | Contributed |
| Constraint coverage | The relations in [constraint vocabulary](#constraint-vocabulary) | 2D covered except smooth and curvature at ends, which arrive with the spline constraints |
| Values as expressions | Every dimensional constraint takes an expression with units and resolves through a parameter scope | Specified |
| Suppression | A suppressed constraint keeps its ID, contributes nothing and appears in no diagnostic | Suppression of individual constraints is not stated; contributed |
| Incremental solve | Reuse clusters whose inputs are unchanged; warm start from the previous solution; resolve only affected clusters | Specified |
| Drag solving | A soft target per pointer sample, minimum displacement of other entities, one call per sample | Specified |
| Cancellation | Abandon an in-flight solve without corrupting the system, and solve again from the last accepted solution | Not stated; contributed |
| Branch stability | Preserve arc direction, loop winding and tangency side against the previous solution, and retry from a perturbed start before failing | Specified |
| Degree-of-freedom report | Per entity, fully constrained, under-constrained with free directions, or over-constrained | Specified |
| Conflict and redundancy sets | Minimal conflicting and minimal redundant sets by constraint ID, with the previous solution untouched and no constraint dropped | Specified |
| Pre-check | Answer whether a candidate constraint would over-constrain or be redundant, without changing the system | Over-constraint is specified; the redundant answer is contributed |
| Budgets | Iteration and time budgets for a solve, plus a separate budget for the diagnostic analysis; typed non-convergence with the residual and the clusters involved | Solve budgets specified; the analysis budget is contributed |
| Tolerance input | Accept a tolerance scaled to the sketch extent from the caller; never derive an absolute mathematical tolerance internally | Not stated; contributed |
| Determinism | Identical solution and identical diagnostics for identical input, independent of thread count, hash order and cluster scheduling | Implied by cluster determinism; making it a stated guarantee is contributed |
| Block instances | Solve a block instance as a cluster with a placement transform and a mapping to the definition's parameters; a flexible instance exposes only its declared internal degrees of freedom | Contributed |
| 3D sketch entities | 3D points, lines, splines and their relations, distinct from the rigid-body mates of assemblies | Not in the current entity list; contributed |
| Diagnostics | Typed cause code, constraint and entity IDs, no panic, bounded analysis, no process abort | Cause codes exist; the no-panic and bounded-analysis guarantees are contributed |
| Corpus | Run the sketch corpus and fail on any change in solutions or diagnostics beyond tolerance | Specified; SolidBuilder contributes the sketch models |

Until a contributed requirement lands, the product takes the narrowest route that keeps one solver:

- A conic enters the solver as its exact rational spline form; the sketch keeps the conic as the
  authored object, and dimensions attach to its parameters.
- A block instance is expanded into its member entities and constraints for solving while the
  authored object stays a block; editing the definition rebuilds the expansion.
- A 3D sketch is solved by the same system when the 3D entity set is available; the product does not
  add a second solver to cover the gap, and the 3D sketch capability ships with it.

## The 200-entity drag scenario

The [overview](overview.md) budget is "under 16 ms per solve" for a 200-entity sketch. This section
defines the scenario that measures it, so the target has one meaning for the solver, the product and
CI. It is a definition, not a measurement: no run exists yet.

### Fixture

One checked-in document with one sketch on a datum plane, generated once from a fixed seed and then
frozen, so a change of geometry is a reviewed corpus change.

| Entity kind | Count | Role in the fixture |
|---|---|---|
| Line | 96 | Outer profile, two pocket outlines, slot sides, construction axes |
| Arc | 40 | Fillets at corners, slot ends, relief arcs |
| Circle | 32 | Hole pattern, boss circles, construction circles |
| Spline | 20 | Six fit points each; two open contours and relief curves |
| Conic | 8 | Apex and rho values; tangent continuity to adjacent arcs |
| Point | 4 | Hole centers and pattern seeds |
| **Total** | **200** | |

| Constraint group | Count |
|---|---|
| Fixed | 2 |
| Coincident | 60 |
| Tangent | 30 |
| Horizontal, vertical | 24 |
| Parallel, perpendicular | 20 |
| Concentric, equal | 18 |
| Symmetric, midpoint | 10 |
| Point on curve (projected) | 8 |
| Dimensions (linear, aligned, angular, radial, diameter) | 48 |
| **Total** | **220** |

The fixture is deliberately under-constrained: eight degrees of freedom remain in three clusters, so
a drag propagates through connected clusters instead of moving a single isolated entity. The sketch
carries one projected entity group so that the drag also exercises a fixed curve.

### Drag script

Two drags of 120 pointer samples each, at a 16.7 ms sample interval, repeated 20 times with the
solution of the previous sample as the start:

- **Drag A** moves one outer-profile vertex 25 mm along the sketch X axis in a straight path.
- **Drag B** moves one arc endpoint 10 mm along the sketch Y axis, which changes the arc's radius and
  the tangent relations at both ends.

Each sample is one solver call with a soft target. A run is 240 samples; the measurement aggregates
4,800 samples over 20 runs, alternating direction between runs. The first ten samples of each drag are
reported as acquisition and excluded from the percentile gates.

### Measurement and gates

Timing starts when the pointer sample enters the solve call and stops when the solution, the degrees
of freedom and the diagnostics for that sample are returned. Display, picking, tessellation and
profile derivation are outside the measured interval and are recorded separately.

| Metric | Gate | Rationale |
|---|---|---|
| Solve time, 50th percentile | at most 8 ms | Leaves half the frame for display and input |
| Solve time, 95th percentile | at most 16 ms | The overview budget; keeps dragging at display rate |
| Worst solve | at most 32 ms | Never loses more than one frame during a drag |
| Failed or non-converged solves | zero | A drag must not fail |
| Branch flips | zero | Dragging must not reverse an arc or a tangency side |
| Differences between repeated runs | zero beyond tolerance | The scenario is a determinism test as well |
| Cold start: system build plus first solve | recorded, not gated | Baseline for regression tracking; a budget is set after the first reference run |
| Profile derivation per sample | recorded, not gated | Shows the cost the display path adds |

Reporting:

- The nightly benchmark job runs the scenario on the reference workstation class named by the suite
  [testing strategy](https://github.com/ACKaraca/arc-suite/blob/main/docs/engineering/testing-strategy.md)
  and stores one row per run with the commit, the machine class, the percentiles and the sample count.
- A regression above 5 percent against the rolling baseline opens an issue automatically; the
  absolute gates above fail the release, not the pull request.
- A failing run publishes the worst samples with the entity, the constraint count and the clusters
  solved, so the cause is visible without a reproducer.

### Companion measurements

The scenario measures the solve only. The other figures that decide whether dragging feels immediate
are recorded next to it and kept out of the gate until each has a budget:

| Figure | Why it is recorded |
|---|---|
| End-to-end drag latency, input event to updated display | Shows what the solve budget leaves for the display path |
| Tessellation and profile derivation per sample | The two derived costs a drag triggers |
| Drag on a fully constrained sketch | Confirms the drag is refused quickly, not solved |
| Drag with a projected entity in the dragged cluster | Confirms fixed curves do not degrade the solve |
| Solve on 1,000 and 10,000 constraints | Tracks the background-solve path for sketches above the interactive size |

## Testing

| Test | What it proves | Runs |
|---|---|---|
| Constraint unit tests | Each kind applies, solves and keeps its branch; each rejection reports a set | Per crate, on every change |
| Solver corpus | Expected solutions and diagnostics for sketches with known outcomes | Nightly |
| Conflict and redundancy tests | Minimality, determinism, the reported IDs, the document being untouched | Per crate |
| Block and projection tests | Block edits propagate; projected entities follow a source edit; a broken source is flagged and frozen | Per crate |
| Determinism | Same solution and diagnostics on one and many threads, and across repeated runs | Nightly |
| Drag performance | The scenario above, on the reference hardware class | Nightly |
| Fuzz | Text form of sketches, DXF and SVG insertion, constraint and reference payloads | Nightly |
| Workflow | W1 step 3 and W2 steps 2–3 ([workflows](../product/workflows.md)) | Nightly |

Solver tests use sketches with known degrees of freedom in each state, and a conflict test seeds a
known minimal set into a solvable sketch and asserts that the reported set equals it. A conflict test
that passes on a superset of the known set is a failure: the guarantee is minimality.

## Acceptance

| Criterion | Where it is specified |
|---|---|
| A 200-entity sketch drags within the solve budget | [The 200-entity drag scenario](#the-200-entity-drag-scenario) |
| A rejected constraint reports a minimal conflicting set and is not applied | [Conflict and redundancy reporting](#conflict-and-redundancy-reporting) |
| Projected geometry follows model edits through persistent references and reports a broken source | [Projected and derived geometry](#projected-and-derived-geometry) |
| A sketch reaches zero degrees of freedom from inferred constraints and parameter-bound dimensions | [The workflow W1 step 3 path](#the-workflow-w1-step-3-path) |
| Every solver requirement is visible to `arc-core` with its status | [Expectations for arc-solve 2D](#expectations-for-arc-solve-2d) |
