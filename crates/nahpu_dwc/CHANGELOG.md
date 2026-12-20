# Changelog

## Unreleased

- Classify the NAHPU schema v27 `preparationHistory` table in the schema
  audit. Its preparation date, method, and notes are not exported to Darwin
  Core yet.
- Map the schema v27 `coordinate::minimumDepthInMeters` and
  `coordinate::maximumDepthInMeters` to `dwc:minimumDepthInMeters` and
  `dwc:maximumDepthInMeters`, and register both terms for the Occurrence and
  Data Package event tables. Fold `siteAttribute::microhabitat` into
  `dwc:habitat`. The dredge or transect end position,
  `coordinate::endDecimalLatitude` and `coordinate::endDecimalLongitude`, is
  classified as unmapped.
- Release as 0.9.0. Depend on `nahpu_db` 0.7.0 and `nahpu_archive` 0.3.2.
- Update `quick-xml` to 0.42 and the `sqlparser` dev dependency to 0.63.
- Align the mapper with NAHPU schema v23. Map ichthyology `fishAttribute` lot
  and individual measurements, `specimenIndividual` lot individuals, the
  `specimenPartIndividual` and `parasiteIndividual` links, and the
  `environment::conductivity` and `environment::dissolvedOxygenPercent` event
  measurements. Classify every new column in the schema audit.
- Align the mapper with NAHPU schema v26, which renames parasites to symbionts.
  Map the `symbiont`, `symbiontDetection`, and `symbiontIndividual` tables and
  the `symbiontID`, `symbiontUuid`, `symbiontExamined`, and `symbiontDetected`
  columns, and keep the `parasite*` names as legacy sources. Classify the new
  `symbiont::interactionType` as a relationship field.

## 0.7.0

- Align the mapper with NAHPU schema v22. `arthropodAttribute` is now
  `invertebrateAttribute`, and its live columns are mapped under the new
  namespace.
- Keep the pre-v19 `arthropodAttribute::` measurement keys as legacy sources,
  alongside the `weather::` keys they parallel. Those columns were removed
  before the table was renamed, so existing sources still spell them that way.

## 0.6.0

- Add `dwc::terms`, the registry of standard terms a Darwin Core bundle may
  write. A column with no registered term is withheld and reported in the
  bundle manifest instead of being published under an invented term IRI.
- Restrict bundle columns to the `dwc`, `dcterms`, and `ac` namespaces. The
  Darwin Core Data Package profile defines no terms of its own.
- Realign the Data Package writer with the ratified class schemas. Taxonomic
  ranks move to a new `identification` table, location and coordinate values
  move to `event`, and values with no class column become assertions.
- Add the `evidenceForOccurrence_fk` link from `material` to `occurrence`.
- Replace the test-only term allow-list with registry-backed assertions.

## 0.5.0

- Align the mapper and structured export contract with NAHPU schema v21 and
  the 2026-05-26 Darwin Core vocabulary.
- Preserve unmapped and colliding JSON and XML fields in the NAHPU namespace.
- Correct parasite, material-entity, and agent mappings and classify every
  persisted schema field.

## 0.4.1

- Add units for arthropod morphometrics and environmental measurements.

## 0.4.0

- Audit schema v17 mappings against current Darwin Core and Dublin Core terms.
- Add verbatim coordinate, determiner, agent, taxonomy, herpetofauna, fossil,
  parasite, associated-data, and relationship mappings.
- Add row-level measurement unit sources for mammal, bird, and herpetofauna
  weights.
- Keep semantically unmatched NAHPU fields out of forced Darwin Core mappings.

## 0.3.0

- Map the canonical mammal, bird, and herpetofauna attribute namespaces.
- Preserve Darwin Core mappings for legacy measurement namespace aliases.

## 0.2.0

- Export Darwin Core Data Packages as tar.gz or ZIP archives.
- Make tar.gz the default Data Package container.
- Report ZIP as a DwC-DP compatibility option.

All notable changes to `nahpu_dwc` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-06-17

### Fixed
- Handled network fetch errors in `build.rs` for `docs.rs` builds.

## [0.1.0] - 2026-06-16

### Added
- Initial Darwin Core conversion utilities and auto-generated data structs.
