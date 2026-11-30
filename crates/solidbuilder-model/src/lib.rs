use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DocumentId(u128);

impl DocumentId {
    pub const fn new(value: u128) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u128 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DefinitionId(u128);

impl DefinitionId {
    pub const fn new(value: u128) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u128 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct OccurrenceId(u128);

impl OccurrenceId {
    pub const fn new(value: u128) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u128 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ComponentKind {
    Part,
    Assembly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LengthUnit {
    Millimeter,
    Meter,
    Inch,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AngleUnit {
    Degree,
    Radian,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MassUnit {
    Kilogram,
    Gram,
    Pound,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpAxis {
    Y,
    Z,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StructureMode {
    Part,
    Assembly,
    Mixed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentSettings {
    pub length_unit: LengthUnit,
    pub angle_unit: AngleUnit,
    pub mass_unit: MassUnit,
    pub precision: u8,
    pub up_axis: UpAxis,
    pub structure_mode: StructureMode,
}

impl Default for DocumentSettings {
    fn default() -> Self {
        Self {
            length_unit: LengthUnit::Millimeter,
            angle_unit: AngleUnit::Degree,
            mass_unit: MassUnit::Kilogram,
            precision: 3,
            up_axis: UpAxis::Z,
            structure_mode: StructureMode::Mixed,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ReferenceResolution {
    Resolved,
    Missing,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DefinitionReference {
    pub document_id: DocumentId,
    pub definition_id: DefinitionId,
    resolution: ReferenceResolution,
}

impl DefinitionReference {
    pub const fn new(document_id: DocumentId, definition_id: DefinitionId) -> Self {
        Self {
            document_id,
            definition_id,
            resolution: ReferenceResolution::Resolved,
        }
    }

    pub const fn missing(document_id: DocumentId, definition_id: DefinitionId) -> Self {
        Self {
            document_id,
            definition_id,
            resolution: ReferenceResolution::Missing,
        }
    }

    pub const fn resolution(self) -> ReferenceResolution {
        self.resolution
    }

    fn set_resolution(&mut self, resolution: ReferenceResolution) {
        self.resolution = resolution;
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Occurrence {
    id: OccurrenceId,
    target: DefinitionReference,
}

impl Occurrence {
    pub const fn id(&self) -> OccurrenceId {
        self.id
    }

    pub const fn target(&self) -> DefinitionReference {
        self.target
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentDefinition {
    id: DefinitionId,
    name: String,
    kind: ComponentKind,
    occurrences: BTreeMap<OccurrenceId, Occurrence>,
}

impl ComponentDefinition {
    pub fn part(id: DefinitionId, name: impl Into<String>) -> Self {
        Self::new(id, name, ComponentKind::Part)
    }

    pub fn assembly(id: DefinitionId, name: impl Into<String>) -> Self {
        Self::new(id, name, ComponentKind::Assembly)
    }

    fn new(id: DefinitionId, name: impl Into<String>, kind: ComponentKind) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            occurrences: BTreeMap::new(),
        }
    }

    pub const fn id(&self) -> DefinitionId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    pub const fn kind(&self) -> ComponentKind {
        self.kind
    }

    pub fn occurrences(&self) -> impl Iterator<Item = &Occurrence> {
        self.occurrences.values()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Document {
    id: DocumentId,
    format_version: u32,
    settings: DocumentSettings,
    definitions: BTreeMap<DefinitionId, ComponentDefinition>,
}

impl Document {
    pub const CURRENT_FORMAT_VERSION: u32 = 1;

    pub fn new(id: DocumentId) -> Self {
        Self {
            id,
            format_version: Self::CURRENT_FORMAT_VERSION,
            settings: DocumentSettings::default(),
            definitions: BTreeMap::new(),
        }
    }

    pub const fn id(&self) -> DocumentId {
        self.id
    }

    pub const fn format_version(&self) -> u32 {
        self.format_version
    }

    pub fn settings(&self) -> &DocumentSettings {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut DocumentSettings {
        &mut self.settings
    }

    pub fn definitions(&self) -> impl Iterator<Item = &ComponentDefinition> {
        self.definitions.values()
    }

    pub fn definition(&self, id: DefinitionId) -> Option<&ComponentDefinition> {
        self.definitions.get(&id)
    }

    pub fn add_definition(&mut self, definition: ComponentDefinition) -> Result<(), ModelError> {
        if self.definitions.contains_key(&definition.id) {
            return Err(ModelError::DuplicateDefinition(definition.id));
        }
        self.definitions.insert(definition.id, definition);
        Ok(())
    }

    pub fn add_occurrence(
        &mut self,
        parent_id: DefinitionId,
        occurrence_id: OccurrenceId,
        target: DefinitionReference,
    ) -> Result<(), ModelError> {
        let parent = self
            .definitions
            .get(&parent_id)
            .ok_or(ModelError::DefinitionNotFound(parent_id))?;
        if parent.kind != ComponentKind::Assembly {
            return Err(ModelError::ParentIsNotAssembly(parent_id));
        }
        if self
            .definitions
            .values()
            .any(|definition| definition.occurrences.contains_key(&occurrence_id))
        {
            return Err(ModelError::DuplicateOccurrence(occurrence_id));
        }
        if target.document_id == self.id && !self.definitions.contains_key(&target.definition_id) {
            return Err(ModelError::DefinitionNotFound(target.definition_id));
        }
        if self.would_create_assembly_cycle(parent_id, target) {
            return Err(ModelError::AssemblyCycle);
        }

        let parent = self
            .definitions
            .get_mut(&parent_id)
            .ok_or(ModelError::DefinitionNotFound(parent_id))?;
        parent.occurrences.insert(
            occurrence_id,
            Occurrence {
                id: occurrence_id,
                target,
            },
        );
        Ok(())
    }

    fn would_create_assembly_cycle(
        &self,
        parent_id: DefinitionId,
        target: DefinitionReference,
    ) -> bool {
        if target.document_id != self.id {
            return false;
        }
        let Some(target_definition) = self.definitions.get(&target.definition_id) else {
            return false;
        };
        if target_definition.kind != ComponentKind::Assembly {
            return false;
        }

        let mut pending = vec![target.definition_id];
        let mut visited = BTreeSet::new();
        while let Some(current_id) = pending.pop() {
            if current_id == parent_id {
                return true;
            }
            if !visited.insert(current_id) {
                continue;
            }
            let Some(current) = self.definitions.get(&current_id) else {
                continue;
            };
            for occurrence in current.occurrences.values() {
                if occurrence.target.document_id == self.id {
                    if let Some(target_definition) =
                        self.definitions.get(&occurrence.target.definition_id)
                    {
                        if target_definition.kind == ComponentKind::Assembly {
                            pending.push(target_definition.id);
                        }
                    }
                }
            }
        }
        false
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DefinitionMove {
    pub definition_id: DefinitionId,
    pub source_document_id: DocumentId,
    pub destination_document_id: DocumentId,
    pub rewritten_occurrences: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Workspace {
    documents: BTreeMap<DocumentId, Document>,
}

impl Workspace {
    pub fn documents(&self) -> impl Iterator<Item = &Document> {
        self.documents.values()
    }

    pub fn document(&self, id: DocumentId) -> Option<&Document> {
        self.documents.get(&id)
    }

    pub fn add_document(&mut self, mut document: Document) -> Result<(), ModelError> {
        if self.documents.contains_key(&document.id) {
            return Err(ModelError::DuplicateDocument(document.id));
        }
        for definition in document.definitions.values() {
            if self
                .documents
                .values()
                .any(|open_document| open_document.definitions.contains_key(&definition.id))
            {
                return Err(ModelError::DuplicateDefinition(definition.id));
            }
            for occurrence_id in definition.occurrences.keys() {
                if self.documents.values().any(|open_document| {
                    open_document.definitions.values().any(|open_definition| {
                        open_definition.occurrences.contains_key(occurrence_id)
                    })
                }) {
                    return Err(ModelError::DuplicateOccurrence(*occurrence_id));
                }
            }
        }

        for definition in document.definitions.values() {
            for occurrence in definition.occurrences.values() {
                if occurrence.target.document_id != document.id
                    && self
                        .definition_for_reference(&document, occurrence.target)
                        .is_none()
                    && occurrence.target.resolution() != ReferenceResolution::Missing
                {
                    return Err(ModelError::UnresolvedReference(occurrence.target));
                }
            }
        }
        if self.would_contain_assembly_cycle(&document) {
            return Err(ModelError::AssemblyCycle);
        }

        let local_definition_ids: BTreeSet<_> = document.definitions.keys().copied().collect();
        for definition in document.definitions.values_mut() {
            for occurrence in definition.occurrences.values_mut() {
                let target_exists = if occurrence.target.document_id == document.id {
                    local_definition_ids.contains(&occurrence.target.definition_id)
                } else {
                    self.document(occurrence.target.document_id)
                        .and_then(|target_document| {
                            target_document.definition(occurrence.target.definition_id)
                        })
                        .is_some()
                };
                let resolution = if target_exists {
                    ReferenceResolution::Resolved
                } else {
                    ReferenceResolution::Missing
                };
                occurrence.target.set_resolution(resolution);
            }
        }
        for open_document in self.documents.values_mut() {
            for definition in open_document.definitions.values_mut() {
                for occurrence in definition.occurrences.values_mut() {
                    if occurrence.target.document_id == document.id {
                        let resolution = if document
                            .definitions
                            .contains_key(&occurrence.target.definition_id)
                        {
                            ReferenceResolution::Resolved
                        } else {
                            ReferenceResolution::Missing
                        };
                        occurrence.target.set_resolution(resolution);
                    }
                }
            }
        }
        self.documents.insert(document.id, document);
        Ok(())
    }

    fn definition_for_reference<'a>(
        &'a self,
        added_document: &'a Document,
        reference: DefinitionReference,
    ) -> Option<&'a ComponentDefinition> {
        if reference.document_id == added_document.id {
            added_document.definition(reference.definition_id)
        } else {
            self.document(reference.document_id)
                .and_then(|document| document.definition(reference.definition_id))
        }
    }

    fn would_contain_assembly_cycle(&self, added_document: &Document) -> bool {
        type Node = (DocumentId, DefinitionId);

        let documents: Vec<_> = self
            .documents
            .values()
            .chain(std::iter::once(added_document))
            .collect();
        let mut edges: BTreeMap<Node, Vec<Node>> = BTreeMap::new();
        let mut incoming = BTreeMap::new();
        for document in &documents {
            for definition in document.definitions.values() {
                if definition.kind == ComponentKind::Assembly {
                    incoming.insert((document.id, definition.id), 0_usize);
                }
            }
        }
        for document in documents {
            for definition in document.definitions.values() {
                if definition.kind != ComponentKind::Assembly {
                    continue;
                }
                let source = (document.id, definition.id);
                for occurrence in definition.occurrences.values() {
                    let Some(target) =
                        self.definition_for_reference(added_document, occurrence.target)
                    else {
                        continue;
                    };
                    if target.kind != ComponentKind::Assembly {
                        continue;
                    }
                    let target_node = (occurrence.target.document_id, target.id);
                    edges.entry(source).or_default().push(target_node);
                    if let Some(count) = incoming.get_mut(&target_node) {
                        *count += 1;
                    }
                }
            }
        }

        let mut ready: VecDeque<Node> = incoming
            .iter()
            .filter_map(|(node, count)| (*count == 0).then_some(*node))
            .collect();
        let mut visited = 0;
        while let Some(node) = ready.pop_front() {
            visited += 1;
            if let Some(targets) = edges.get(&node) {
                for target in targets {
                    if let Some(count) = incoming.get_mut(target) {
                        *count -= 1;
                        if *count == 0 {
                            ready.push_back(*target);
                        }
                    }
                }
            }
        }
        visited != incoming.len()
    }

    pub fn move_definition(
        &mut self,
        source_id: DocumentId,
        destination_id: DocumentId,
        definition_id: DefinitionId,
    ) -> Result<DefinitionMove, ModelError> {
        if source_id == destination_id {
            return Err(ModelError::SameSourceAndDestination);
        }
        let source = self
            .documents
            .get(&source_id)
            .ok_or(ModelError::DocumentNotFound(source_id))?;
        let destination = self
            .documents
            .get(&destination_id)
            .ok_or(ModelError::DocumentNotFound(destination_id))?;
        if !source.definitions.contains_key(&definition_id) {
            return Err(ModelError::DefinitionNotFound(definition_id));
        }
        if destination.definitions.contains_key(&definition_id) {
            return Err(ModelError::DuplicateDefinition(definition_id));
        }

        let Some(mut moved_definition) = self
            .documents
            .get_mut(&source_id)
            .and_then(|document| document.definitions.remove(&definition_id))
        else {
            return Err(ModelError::DefinitionNotFound(definition_id));
        };

        let old_reference = DefinitionReference::new(source_id, definition_id);
        let new_reference = DefinitionReference::new(destination_id, definition_id);
        let mut rewritten_occurrences = 0;
        for occurrence in moved_definition.occurrences.values_mut() {
            if occurrence.target == old_reference {
                occurrence.target = new_reference;
                rewritten_occurrences += 1;
            }
        }
        for document in self.documents.values_mut() {
            for definition in document.definitions.values_mut() {
                for occurrence in definition.occurrences.values_mut() {
                    if occurrence.target == old_reference {
                        occurrence.target = new_reference;
                        rewritten_occurrences += 1;
                    }
                }
            }
        }
        if let Some(destination) = self.documents.get_mut(&destination_id) {
            destination
                .definitions
                .insert(definition_id, moved_definition);
        }

        Ok(DefinitionMove {
            definition_id,
            source_document_id: source_id,
            destination_document_id: destination_id,
            rewritten_occurrences,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelError {
    DuplicateDocument(DocumentId),
    DuplicateDefinition(DefinitionId),
    DuplicateOccurrence(OccurrenceId),
    DocumentNotFound(DocumentId),
    DefinitionNotFound(DefinitionId),
    UnresolvedReference(DefinitionReference),
    ParentIsNotAssembly(DefinitionId),
    AssemblyCycle,
    SameSourceAndDestination,
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateDocument(id) => write!(f, "document {} already exists", id.get()),
            Self::DuplicateDefinition(id) => {
                write!(f, "component definition {} already exists", id.get())
            }
            Self::DuplicateOccurrence(id) => write!(f, "occurrence {} already exists", id.get()),
            Self::DocumentNotFound(id) => write!(f, "document {} was not found", id.get()),
            Self::DefinitionNotFound(id) => {
                write!(f, "component definition {} was not found", id.get())
            }
            Self::UnresolvedReference(reference) => write!(
                f,
                "component definition {} in document {} must be resolved or marked missing",
                reference.definition_id.get(),
                reference.document_id.get()
            ),
            Self::ParentIsNotAssembly(id) => {
                write!(f, "component definition {} is not an assembly", id.get())
            }
            Self::AssemblyCycle => f.write_str("assembly occurrence would create a cycle"),
            Self::SameSourceAndDestination => {
                f.write_str("source and destination documents must differ")
            }
        }
    }
}

impl std::error::Error for ModelError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: u128) -> DocumentId {
        DocumentId::new(value)
    }

    fn definition_id(value: u128) -> DefinitionId {
        DefinitionId::new(value)
    }

    fn occurrence_id(value: u128) -> OccurrenceId {
        OccurrenceId::new(value)
    }

    #[test]
    fn document_holds_multiple_part_definitions() {
        let mut document = Document::new(id(1));
        document
            .add_definition(ComponentDefinition::part(definition_id(10), "Part A"))
            .expect("first definition should be accepted");
        document
            .add_definition(ComponentDefinition::part(definition_id(11), "Part B"))
            .expect("second definition should be accepted");

        assert_eq!(document.format_version(), Document::CURRENT_FORMAT_VERSION);
        assert_eq!(document.definitions().count(), 2);
        assert_eq!(document.settings().length_unit, LengthUnit::Millimeter);
    }

    #[test]
    fn occurrence_requires_assembly_parent_and_existing_local_target() {
        let mut document = Document::new(id(1));
        document
            .add_definition(ComponentDefinition::part(definition_id(10), "Part"))
            .expect("part should be accepted");

        assert_eq!(
            document.add_occurrence(
                definition_id(10),
                occurrence_id(20),
                DefinitionReference::new(id(1), definition_id(10)),
            ),
            Err(ModelError::ParentIsNotAssembly(definition_id(10)))
        );

        document
            .add_definition(ComponentDefinition::assembly(definition_id(11), "Assembly"))
            .expect("assembly should be accepted");
        assert_eq!(
            document.add_occurrence(
                definition_id(11),
                occurrence_id(20),
                DefinitionReference::new(id(1), definition_id(99)),
            ),
            Err(ModelError::DefinitionNotFound(definition_id(99)))
        );
    }

    #[test]
    fn document_rejects_recursive_assembly_occurrences() {
        let mut document = Document::new(id(1));
        document
            .add_definition(ComponentDefinition::assembly(definition_id(10), "First"))
            .expect("first assembly should be accepted");
        document
            .add_definition(ComponentDefinition::assembly(definition_id(11), "Second"))
            .expect("second assembly should be accepted");
        document
            .add_occurrence(
                definition_id(11),
                occurrence_id(20),
                DefinitionReference::new(id(1), definition_id(10)),
            )
            .expect("first direction should be accepted");

        assert_eq!(
            document.add_occurrence(
                definition_id(10),
                occurrence_id(21),
                DefinitionReference::new(id(1), definition_id(11)),
            ),
            Err(ModelError::AssemblyCycle)
        );
    }

    #[test]
    fn moving_definition_preserves_id_and_rewrites_open_workspace_references() {
        let source_id = id(1);
        let destination_id = id(2);
        let external_id = id(3);
        let moved_id = definition_id(10);
        let mut workspace = Workspace::default();

        let mut source = Document::new(source_id);
        source
            .add_definition(ComponentDefinition::part(moved_id, "Moved part"))
            .expect("definition should be accepted");
        source
            .add_definition(ComponentDefinition::assembly(
                definition_id(11),
                "Source assembly",
            ))
            .expect("assembly should be accepted");
        source
            .add_occurrence(
                definition_id(11),
                occurrence_id(20),
                DefinitionReference::new(source_id, moved_id),
            )
            .expect("local occurrence should be accepted");
        workspace
            .add_document(source)
            .expect("source document should be accepted");

        let mut destination = Document::new(destination_id);
        destination
            .add_definition(ComponentDefinition::assembly(
                definition_id(12),
                "Destination",
            ))
            .expect("assembly should be accepted");
        workspace
            .add_document(destination)
            .expect("destination document should be accepted");

        let mut external = Document::new(external_id);
        external
            .add_definition(ComponentDefinition::assembly(definition_id(13), "External"))
            .expect("assembly should be accepted");
        external
            .add_occurrence(
                definition_id(13),
                occurrence_id(21),
                DefinitionReference::new(source_id, moved_id),
            )
            .expect("external reference should be accepted");
        workspace
            .add_document(external)
            .expect("external document should be accepted");

        let result = workspace
            .move_definition(source_id, destination_id, moved_id)
            .expect("definition should move");

        assert_eq!(result.definition_id, moved_id);
        assert_eq!(result.rewritten_occurrences, 2);
        assert!(workspace
            .document(source_id)
            .and_then(|document| document.definition(moved_id))
            .is_none());
        assert_eq!(
            workspace
                .document(destination_id)
                .and_then(|document| document.definition(moved_id))
                .map(ComponentDefinition::id),
            Some(moved_id)
        );
        let source_reference = workspace
            .document(source_id)
            .and_then(|document| document.definition(definition_id(11)))
            .and_then(|definition| definition.occurrences().next())
            .map(Occurrence::target);
        let external_reference = workspace
            .document(external_id)
            .and_then(|document| document.definition(definition_id(13)))
            .and_then(|definition| definition.occurrences().next())
            .map(Occurrence::target);
        let expected = DefinitionReference::new(destination_id, moved_id);
        assert_eq!(source_reference, Some(expected));
        assert_eq!(external_reference, Some(expected));
    }

    #[test]
    fn workspace_rejects_duplicate_definition_ids_across_documents() {
        let definition_id = definition_id(10);
        let mut workspace = Workspace::default();
        let mut first = Document::new(id(1));
        first
            .add_definition(ComponentDefinition::part(definition_id, "First"))
            .expect("definition should be accepted");
        workspace
            .add_document(first)
            .expect("first document should be accepted");

        let mut second = Document::new(id(2));
        second
            .add_definition(ComponentDefinition::part(definition_id, "Second"))
            .expect("document definitions are locally unique");

        assert_eq!(
            workspace.add_document(second),
            Err(ModelError::DuplicateDefinition(definition_id))
        );
        assert_eq!(workspace.documents().count(), 1);
    }

    #[test]
    fn workspace_requires_missing_state_for_unavailable_external_targets() {
        let mut document = Document::new(id(1));
        document
            .add_definition(ComponentDefinition::assembly(definition_id(10), "Assembly"))
            .expect("assembly should be accepted");
        document
            .add_occurrence(
                definition_id(10),
                occurrence_id(20),
                DefinitionReference::new(id(2), definition_id(11)),
            )
            .expect("external occurrences are allowed in a document");
        let mut workspace = Workspace::default();

        assert_eq!(
            workspace.add_document(document),
            Err(ModelError::UnresolvedReference(DefinitionReference::new(
                id(2),
                definition_id(11)
            )))
        );
        assert!(workspace.documents().next().is_none());
    }

    #[test]
    fn workspace_resolves_missing_reference_when_target_document_opens() {
        let mut workspace = Workspace::default();
        let mut referencing_document = Document::new(id(1));
        referencing_document
            .add_definition(ComponentDefinition::assembly(definition_id(10), "Assembly"))
            .expect("assembly should be accepted");
        referencing_document
            .add_occurrence(
                definition_id(10),
                occurrence_id(20),
                DefinitionReference::missing(id(2), definition_id(11)),
            )
            .expect("missing external target should be represented");
        workspace
            .add_document(referencing_document)
            .expect("missing target reference should be accepted");

        let mut target_document = Document::new(id(2));
        target_document
            .add_definition(ComponentDefinition::part(definition_id(11), "Part"))
            .expect("target definition should be accepted");
        workspace
            .add_document(target_document)
            .expect("target document should be accepted");

        let resolution = workspace
            .document(id(1))
            .and_then(|document| document.definition(definition_id(10)))
            .and_then(|definition| definition.occurrences().next())
            .map(|occurrence| occurrence.target().resolution());
        assert_eq!(resolution, Some(ReferenceResolution::Resolved));
    }

    #[test]
    fn workspace_rejects_assembly_cycles_across_documents() {
        let mut workspace = Workspace::default();
        let mut first_document = Document::new(id(1));
        first_document
            .add_definition(ComponentDefinition::assembly(definition_id(10), "First"))
            .expect("first assembly should be accepted");
        first_document
            .add_occurrence(
                definition_id(10),
                occurrence_id(20),
                DefinitionReference::missing(id(2), definition_id(11)),
            )
            .expect("missing external target should be represented");
        workspace
            .add_document(first_document)
            .expect("first document should be accepted");

        let mut second_document = Document::new(id(2));
        second_document
            .add_definition(ComponentDefinition::assembly(definition_id(11), "Second"))
            .expect("second assembly should be accepted");
        second_document
            .add_occurrence(
                definition_id(11),
                occurrence_id(21),
                DefinitionReference::missing(id(1), definition_id(10)),
            )
            .expect("missing external target should be represented");

        assert_eq!(
            workspace.add_document(second_document),
            Err(ModelError::AssemblyCycle)
        );
        assert_eq!(workspace.documents().count(), 1);
        let resolution = workspace
            .document(id(1))
            .and_then(|document| document.definition(definition_id(10)))
            .and_then(|definition| definition.occurrences().next())
            .map(|occurrence| occurrence.target().resolution());
        assert_eq!(resolution, Some(ReferenceResolution::Missing));
    }
}
