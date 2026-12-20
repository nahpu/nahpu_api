//! # Darwin Core Mapper
//!
//! This module contains the mapping logic from the NAHPU database schema
//! to the Darwin Core standard terms. This mapping is manually defined based on
//! the [persistence data documentation](https://nahpu.app/en/contributing/code/database/).

pub mod terms;

/// A utility struct for mapping NAHPU schema names to Darwin Core terms.
pub struct DwcMapper;

/// Describes how one NAHPU source field is represented in a flat Darwin Core
/// export. A source can emit more than one column (for example a measurement
/// emits type, value, and unit) and visible headers are intentionally allowed
/// to repeat between source fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DwcMapping {
    pub headers: Vec<&'static str>,
    pub measurement_type: Option<&'static str>,
    pub measurement_unit: Option<&'static str>,
    pub measurement_unit_source: Option<&'static str>,
}

impl DwcMapper {
    // --- Public entry point ---
    /// Maps a table and column name from the Nahpu schema to the corresponding Darwin Core term.
    pub fn get_dwc_term(table_name: &str, column_name: &str) -> Option<&'static str> {
        match table_name {
            "project" => Self::map_project_column(column_name),
            "site" => Self::map_site_column(column_name),
            "geography" => Self::map_geography_column(column_name),
            "siteAttribute" => Self::map_site_attribute_column(column_name),
            "fossilSite" => Self::map_fossil_site_column(column_name),
            "coordinate" => Self::map_coordinate_column(column_name),
            "collEvent" => Self::map_coll_event_column(column_name),
            "collPersonnel" => Self::map_coll_personnel_column(column_name),
            "collMethod" | "collEffort" => Self::map_coll_method_column(column_name),
            "narrative" => Self::map_narrative_column(column_name),
            "media" => Self::map_media_column(column_name),
            "associatedData" => Self::map_associated_data_column(column_name),
            "personnel" => Self::map_personnel_column(column_name),
            "taxonomy" => Self::map_taxonomy_column(column_name),
            "specimen" => Self::map_specimen_column(column_name),
            "specimenPart" => Self::map_specimen_part_column(column_name),
            "narrativeMedia" => Self::map_narrative_media_column(column_name),
            "siteMedia" => Self::map_site_media_column(column_name),
            "specimenMedia" => Self::map_specimen_media_column(column_name),
            "personnelList" => Self::map_personnel_list_column(column_name),
            "environment" | "weather" => Self::map_environment_column(column_name),
            "mammalAttribute" => Self::map_mammal_attribute_column(column_name),
            "birdAttribute" => Self::map_bird_attribute_column(column_name),
            "herpAttribute" => Self::map_herp_attribute_column(column_name),
            "invertebrateAttribute" => Self::map_invertebrate_attribute_column(column_name),
            "fossilAttribute" => Self::map_fossil_attribute_column(column_name),
            "fishAttribute" => Self::map_fish_attribute_column(column_name),
            "specimenIndividual" => Self::map_specimen_individual_column(column_name),
            // v26 renamed `parasite` and `parasiteDetection` to symbionts.
            "symbiontDetection" | "parasiteDetection" => {
                Self::map_symbiont_detection_column(column_name)
            }
            "symbiont" | "parasite" => Self::map_symbiont_column(column_name),
            "eventMedia" => Self::map_event_media_column(column_name),
            "eventAssociatedData" => Self::map_event_associated_data_column(column_name),
            "siteAssociatedData" => Self::map_site_associated_data_column(column_name),
            "specimenAssociatedData" => Self::map_specimen_associated_data_column(column_name),
            _ => None,
        }
    }

    /// Resolves a NAHPU source key in `table::field` form to a Darwin Core term.
    ///
    /// This is the preferred entry point for flat exports because it keeps the
    /// source-key parsing and table aliases in the Darwin Core crate.
    pub fn get_dwc_term_for_source_key(source_key: &str) -> Option<&'static str> {
        let (table_name, column_name) = source_key.split_once("::")?;
        let table_name = match table_name {
            "event" => "collEvent",
            "mammalMeasurement" => "mammalAttribute",
            "avianMeasurement" => "birdAttribute",
            "herpMeasurement" => "herpAttribute",
            table_name => table_name,
        };
        Self::get_dwc_term(table_name, column_name)
    }

    /// Resolves a source key to its complete tabular Darwin Core mapping.
    ///
    /// Most sources emit a single direct term. Measurements deliberately emit
    /// a repeated MeasurementOrFact column group so that every selected NAHPU
    /// measurement retains its type and unit in a flat export.
    pub fn get_dwc_mapping_for_source_key(source_key: &str) -> Option<DwcMapping> {
        if let Some(mapping) = Self::measurement_mapping(source_key) {
            return Some(mapping);
        }

        match source_key {
            "coordinate::elevationInMeter" => Some(DwcMapping {
                headers: vec![
                    "dwc:minimumElevationInMeters",
                    "dwc:maximumElevationInMeters",
                ],
                measurement_type: None,
                measurement_unit: None,
                measurement_unit_source: None,
            }),
            "specimenPart::type" => Some(DwcMapping {
                headers: vec!["dwc:materialEntityType", "dwc:objectQuantityType"],
                measurement_type: None,
                measurement_unit: None,
                measurement_unit_source: None,
            }),
            "specimenPart::count" => Some(DwcMapping {
                headers: vec!["dwc:objectQuantity"],
                measurement_type: None,
                measurement_unit: None,
                measurement_unit_source: None,
            }),
            _ => Self::get_dwc_term_for_source_key(source_key).map(|header| DwcMapping {
                headers: vec![header],
                measurement_type: None,
                measurement_unit: None,
                measurement_unit_source: None,
            }),
        }
    }

    fn measurement_mapping(source_key: &str) -> Option<DwcMapping> {
        let legacy_alias = match source_key.split_once("::") {
            Some(("mammalMeasurement", column)) => Some(format!("mammalAttribute::{column}")),
            Some(("avianMeasurement", column)) => Some(format!("birdAttribute::{column}")),
            Some(("herpMeasurement", column)) => Some(format!("herpAttribute::{column}")),
            _ => None,
        };
        let source_key = legacy_alias.as_deref().unwrap_or(source_key);
        let (measurement_type, measurement_unit) = match source_key {
            "mammalAttribute::totalLength" => ("total length", Some("mm")),
            "mammalAttribute::tailLength" => ("tail length", Some("mm")),
            "mammalAttribute::hindFootLength" => ("hind foot length", Some("mm")),
            "mammalAttribute::earLength" => ("ear length", Some("mm")),
            "mammalAttribute::forearm" => ("forearm length", Some("mm")),
            "mammalAttribute::tibia" => ("tibia length", Some("mm")),
            "mammalAttribute::weight" => ("weight", Some("g")),
            "mammalAttribute::frequencyMax" => ("maximum frequency", Some("kHz")),
            "mammalAttribute::frequencyMin" => ("minimum frequency", Some("kHz")),
            "mammalAttribute::frequencyAtMaxEnergy" => ("frequency at maximum energy", Some("kHz")),
            "mammalAttribute::duration" => ("echolocation duration", Some("s")),
            "mammalAttribute::testisPosition" => ("testis position", None),
            "mammalAttribute::testisLength" => ("testis length", Some("mm")),
            "mammalAttribute::testisWidth" => ("testis width", Some("mm")),
            "mammalAttribute::epididymisAppearance" => ("epididymis appearance", None),
            "mammalAttribute::leftPlacentalScars" => ("left placental scars", None),
            "mammalAttribute::rightPlacentalScars" => ("right placental scars", None),
            "mammalAttribute::mammaeCondition" => ("mammae condition", None),
            "mammalAttribute::mammaeInguinalCount" => ("inguinal mammae count", None),
            "mammalAttribute::mammaeAxillaryCount" => ("axillary mammae count", None),
            "mammalAttribute::mammaeAbdominalCount" => ("abdominal mammae count", None),
            "mammalAttribute::vaginaOpening" => ("vagina opening", None),
            "mammalAttribute::pubicSymphysis" => ("pubic symphysis", None),
            "mammalAttribute::embryoLeftCount" => ("left embryo count", None),
            "mammalAttribute::embryoRightCount" => ("right embryo count", None),
            "mammalAttribute::embryoCR" => ("embryo crown-rump length", Some("mm")),
            "mammalAttribute::echolocation" => ("echolocation", None),
            "birdAttribute::weight" => ("weight", Some("g")),
            "birdAttribute::wingspan" => ("wingspan", Some("mm")),
            "birdAttribute::bursaWidth" => ("bursa width", Some("mm")),
            "birdAttribute::bursaLength" => ("bursa length", Some("mm")),
            "birdAttribute::testisLength" => ("testis length", Some("mm")),
            "birdAttribute::testisWidth" => ("testis width", Some("mm")),
            "birdAttribute::ovaryLength" => ("ovary length", Some("mm")),
            "birdAttribute::ovaryWidth" => ("ovary width", Some("mm")),
            "birdAttribute::oviductWidth" => ("oviduct width", Some("mm")),
            "birdAttribute::firstOvaSize" => ("first ova size", Some("mm")),
            "birdAttribute::secondOvaSize" => ("second ova size", Some("mm")),
            "birdAttribute::thirdOvaSize" => ("third ova size", Some("mm")),
            "birdAttribute::skullOssification" => ("skull ossification", Some("%")),
            "birdAttribute::irisColor" => ("iris color", None),
            "birdAttribute::irisHex" => ("iris color hex", None),
            "birdAttribute::billColor" => ("bill color", None),
            "birdAttribute::billHex" => ("bill color hex", None),
            "birdAttribute::maxillaColor" => ("maxilla color", None),
            "birdAttribute::maxillaHex" => ("maxilla color hex", None),
            "birdAttribute::mandibleColor" => ("mandible color", None),
            "birdAttribute::mandibleHex" => ("mandible color hex", None),
            "birdAttribute::toeColor" | "birdAttribute::footColor" => ("toe color", None),
            "birdAttribute::toeHex" | "birdAttribute::footHex" => ("toe color hex", None),
            "birdAttribute::tarsusColor" => ("tarsus color", None),
            "birdAttribute::tarsusHex" => ("tarsus color hex", None),
            "birdAttribute::broodPatch" => ("brood patch", None),
            "birdAttribute::hasBursa" => ("bursa present", None),
            "birdAttribute::fat" => ("fat score", None),
            "birdAttribute::stomachContent" => ("stomach content", None),
            "birdAttribute::testisRemark" => ("testis remarks", None),
            "birdAttribute::ovaryAppearance" => ("ovary appearance", None),
            "birdAttribute::oviductAppearance" => ("oviduct appearance", None),
            "birdAttribute::ovaryRemark" => ("ovary remarks", None),
            "birdAttribute::wingIsMolt" => ("wing molt present", None),
            "birdAttribute::wingMolt" => ("wing molt", None),
            "birdAttribute::tailIsMolt" => ("tail molt present", None),
            "birdAttribute::tailMolt" => ("tail molt", None),
            "birdAttribute::bodyMolt" => ("body molt", None),
            "birdAttribute::moltRemark" => ("molt remarks", None),
            "herpAttribute::weight" => ("weight", Some("g")),
            "herpAttribute::svl" => ("snout-vent length", Some("cm")),
            "invertebrateAttribute::headWidth" => ("head width", Some("mm")),
            "invertebrateAttribute::bodyLength" => ("body length", Some("mm")),
            "invertebrateAttribute::wingspanUpper" => ("upper wingspan", Some("mm")),
            "invertebrateAttribute::wingspanLower" => ("lower wingspan", Some("mm")),
            "invertebrateAttribute::hostPart" => ("host part", None),
            // Pre-v19 columns, kept under the table's pre-v22 name because
            // that is how existing sources spell them.
            "arthropodAttribute::canopyAffinity" => ("canopy affinity", None),
            "arthropodAttribute::canopyCover" => ("canopy cover", None),
            "siteAttribute::canopyCover" => ("canopy cover", None),
            "fossilAttribute::weight" => ("weight", Some("g")),
            "fishAttribute::standardLength" | "specimenIndividual::standardLength" => {
                ("standard length", Some("mm"))
            }
            "fishAttribute::totalLength" | "specimenIndividual::totalLength" => {
                ("total length", Some("mm"))
            }
            "fishAttribute::weight" | "specimenIndividual::weight" => ("weight", Some("g")),
            "fishAttribute::minStandardLength" => ("minimum standard length", Some("mm")),
            "fishAttribute::maxStandardLength" => ("maximum standard length", Some("mm")),
            "fishAttribute::minTotalLength" => ("minimum total length", Some("mm")),
            "fishAttribute::maxTotalLength" => ("maximum total length", Some("mm")),
            "fishAttribute::minWeight" => ("minimum weight", Some("g")),
            "fishAttribute::maxWeight" => ("maximum weight", Some("g")),
            "symbiontDetection::symbiontExamined" | "parasiteDetection::parasiteExamined" => {
                ("symbionts examined", None)
            }
            "symbiontDetection::symbiontDetected" | "parasiteDetection::parasiteDetected" => {
                ("symbionts detected", None)
            }
            "environment::lowestDayTempC" | "weather::lowestDayTempC" => {
                ("lowest day temperature", Some("°C"))
            }
            "environment::highestDayTempC" | "weather::highestDayTempC" => {
                ("highest day temperature", Some("°C"))
            }
            "environment::lowestNightTempC" | "weather::lowestNightTempC" => {
                ("lowest night temperature", Some("°C"))
            }
            "environment::highestNightTempC" | "weather::highestNightTempC" => {
                ("highest night temperature", Some("°C"))
            }
            "environment::averageHumidity" | "weather::averageHumidity" => {
                ("average humidity", Some("%"))
            }
            "environment::dewPointTemp" | "weather::dewPointTemp" => {
                ("dew point temperature", Some("°C"))
            }
            "environment::sunriseTime" | "weather::sunriseTime" => ("sunrise", Some("hh:mm:ss")),
            "environment::sunsetTime" | "weather::sunsetTime" => ("sunset", Some("hh:mm:ss")),
            "environment::moonPhase" | "weather::moonPhase" => ("moon phase", None),
            "environment::cloudCover" | "weather::cloudCover" => ("cloud cover", Some("okta")),
            "environment::rainfallInMm" | "weather::rainfallInMm" => ("rainfall", Some("mm")),
            "environment::ambientTemperature"
            | "weather::ambientTemperature"
            | "arthropodAttribute::ambientTemperature" => ("ambient temperature", Some("°C")),
            "environment::ambientHumidity"
            | "weather::ambientHumidity"
            | "arthropodAttribute::ambientHumidity" => ("ambient humidity", Some("%")),
            "environment::waterTemperature"
            | "weather::waterTemperature"
            | "arthropodAttribute::waterTemperature" => ("water temperature", Some("°C")),
            "environment::pH" | "weather::pH" | "arthropodAttribute::pH" => ("pH", None),
            "environment::dissolvedOxygen"
            | "weather::dissolvedOxygen"
            | "arthropodAttribute::dissolvedOxygen" => ("dissolved oxygen", Some("mg/L")),
            "environment::flowVelocity"
            | "weather::flowVelocity"
            | "arthropodAttribute::flowVelocity" => ("flow velocity", Some("m/s")),
            "environment::conductivity" => ("conductivity", Some("µS/cm")),
            "environment::dissolvedOxygenPercent" => ("dissolved oxygen saturation", Some("%")),
            _ => return None,
        };
        Some(DwcMapping {
            headers: vec![
                "dwc:measurementType",
                "dwc:measurementValue",
                "dwc:measurementUnit",
            ],
            measurement_type: Some(measurement_type),
            measurement_unit,
            measurement_unit_source: match source_key {
                "mammalAttribute::weight" => Some("mammalAttribute::weightUnit"),
                "birdAttribute::weight" => Some("birdAttribute::weightUnit"),
                "herpAttribute::weight" => Some("herpAttribute::weightUnit"),
                "fossilAttribute::weight" => Some("fossilAttribute::weightUnit"),
                "fishAttribute::weight"
                | "fishAttribute::minWeight"
                | "fishAttribute::maxWeight" => Some("fishAttribute::weightUnit"),
                "specimenIndividual::weight" => Some("specimenIndividual::weightUnit"),
                _ => None,
            },
        })
    }

    fn map_project_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "uuid" => Some("dwc:projectID"),
            "name" => Some("dwc:projectTitle"),
            "created" => Some("dcterms:created"),
            "lastAccessed" => Some("dcterms:modified"),
            _ => None,
        }
    }

    fn map_site_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "siteID" | "siteId" => Some("dwc:locationID"),
            "projectUuid" => Some("dwc:datasetID"),
            "country" => Some("dwc:country"),
            "islandGroup" => Some("dwc:islandGroup"),
            "stateProvince" => Some("dwc:stateProvince"),
            "county" => Some("dwc:county"),
            "municipality" => Some("dwc:municipality"),
            "locality" => Some("dwc:verbatimLocality"),
            "remark" => Some("dwc:locationRemarks"),
            "habitatType" | "microhabitat" | "habitatCondition" | "habitatDescription" => {
                Some("dwc:habitat")
            }
            _ => None,
        }
    }

    /// Maps the shared locality table introduced in Nahpu schema v21.
    ///
    /// These columns previously lived on `site`, so the geography arms of
    /// [`Self::map_site_column`] are kept as the legacy alias for records
    /// exported before the move.
    fn map_geography_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "country" => Some("dwc:country"),
            "islandGroup" => Some("dwc:islandGroup"),
            "stateProvince" => Some("dwc:stateProvince"),
            "county" => Some("dwc:county"),
            "municipality" => Some("dwc:municipality"),
            "locality" => Some("dwc:verbatimLocality"),
            _ => None,
        }
    }

    fn map_site_attribute_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "siteID" | "siteId" => Some("dwc:locationID"),
            "habitatType" | "microhabitat" | "habitatCondition" | "habitatDescription" => {
                Some("dwc:habitat")
            }
            _ => None,
        }
    }

    fn map_fossil_site_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "siteID" | "siteId" => Some("dwc:locationID"),
            "formation" => Some("dwc:formation"),
            "narrowerGeologicStage" => Some("dwc:latestAgeOrHighestStage"),
            "broaderGeologicStage" => Some("dwc:earliestAgeOrLowestStage"),
            _ => None,
        }
    }

    fn map_coordinate_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "nameId" => Some("dwc:locationID"),
            "siteID" | "siteId" => Some("dwc:locationID"),
            "decimalLatitude" => Some("dwc:decimalLatitude"),
            "decimalLongitude" => Some("dwc:decimalLongitude"),
            "verbatimLatitude" => Some("dwc:verbatimLatitude"),
            "verbatimLongitude" => Some("dwc:verbatimLongitude"),
            "verbatimCoordinates" => Some("dwc:verbatimCoordinates"),
            "verbatimCoordinateSystem" => Some("dwc:verbatimCoordinateSystem"),
            "elevationInMeter" => Some("dwc:minimumElevationInMeters"),
            "minimumDepthInMeters" => Some("dwc:minimumDepthInMeters"),
            "maximumDepthInMeters" => Some("dwc:maximumDepthInMeters"),
            "datum" => Some("dwc:geodeticDatum"),
            "uncertaintyInMeters" => Some("dwc:coordinateUncertaintyInMeters"),
            "notes" => Some("dwc:georeferenceRemarks"),
            _ => None,
        }
    }

    fn map_coll_event_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "id" => Some("dwc:eventID"),
            "projectUuid" => Some("dwc:datasetID"),
            "siteID" | "siteId" => Some("dwc:locationID"),
            "startDate" | "endDate" => Some("dwc:eventDate"),
            "startTime" | "endTime" => Some("dwc:eventTime"),
            "primaryCollMethod" => Some("dwc:samplingProtocol"),
            "collMethodNotes" => Some("dwc:samplingEffort"),
            "personnel" => Some("dwc:recordedBy"),
            _ => None,
        }
    }

    fn map_coll_personnel_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "eventID" | "eventId" => Some("dwc:eventID"),
            "personnelId" => Some("dwc:recordedByID"),
            "name" => Some("dwc:recordedBy"),
            _ => None,
        }
    }

    fn map_coll_method_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "eventID" | "eventId" => Some("dwc:eventID"),
            "method" => Some("dwc:samplingProtocol"),
            "notes" => Some("dwc:samplingEffort"),
            _ => None,
        }
    }

    fn map_narrative_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "projectUuid" => Some("dwc:datasetID"),
            "siteID" | "siteId" => Some("dwc:locationID"),
            "date" => Some("dcterms:date"),
            _ => None,
        }
    }

    fn map_media_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "primaryId" | "secondaryId" => Some("dcterms:identifier"),
            "projectUuid" => Some("dwc:datasetID"),
            "category" => Some("dcterms:type"),
            "tag" => Some("dcterms:subject"),
            "taken" => Some("dcterms:created"),
            "camera" | "lenses" | "additionalExif" => Some("dcterms:description"),
            "personnelId" => Some("dcterms:creator"),
            "fileName" => Some("dcterms:title"),
            "uri" => Some("dcterms:identifier"),
            "caption" => Some("dcterms:description"),
            _ => None,
        }
    }

    fn map_associated_data_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "primaryId" => Some("dcterms:identifier"),
            "projectUuid" => Some("dwc:datasetID"),
            "name" => Some("dcterms:title"),
            "type" => Some("dcterms:type"),
            "date" => Some("dcterms:created"),
            "description" => Some("dcterms:description"),
            "uri" | "url" => Some("dcterms:identifier"),
            _ => None,
        }
    }

    fn map_personnel_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "uuid" | "orcid" => Some("dwc:agentID"),
            "name" => Some("dwc:preferredAgentName"),
            "notes" => Some("dwc:agentRemarks"),
            _ => None,
        }
    }

    fn map_taxonomy_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "id" => Some("dwc:taxonID"),
            "taxonClass" => Some("dwc:class"),
            "taxonRank" => Some("dwc:taxonRank"),
            "kingdom" => Some("dwc:kingdom"),
            "phylum" => Some("dwc:phylum"),
            "taxonOrder" => Some("dwc:order"),
            "taxonFamily" => Some("dwc:family"),
            "genus" => Some("dwc:genus"),
            "specificEpithet" => Some("dwc:specificEpithet"),
            "subspecificEpithet" => Some("dwc:infraspecificEpithet"),
            "authors" => Some("dwc:scientificNameAuthorship"),
            "commonName" => Some("dwc:vernacularName"),
            "notes" => Some("dwc:taxonRemarks"),
            _ => None,
        }
    }

    fn map_specimen_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "uuid" => Some("dwc:occurrenceID"),
            "projectUuid" => Some("dwc:datasetID"),
            "speciesID" | "speciesId" => Some("dwc:taxonID"),
            "scientificName" => Some("dwc:scientificName"),
            "iDMethod" => Some("dwc:identificationType"),
            "iDConfidence" => Some("dwc:identificationVerificationStatus"),
            "taxonGroup" => Some("dwc:higherClassification"),
            "collectionDate" | "captureDate" => Some("dwc:eventDate"),
            "collectionTime" | "captureTime" => Some("dwc:eventTime"),
            "trapType" | "methodID" | "methodId" | "collMethodID" | "collMethodId" => {
                Some("dwc:samplingProtocol")
            }
            "coordinateID" | "coordinateId" => Some("dwc:locationID"),
            "collPersonnelID" | "collPersonnelId" => Some("dwc:recordedByID"),
            "determiner" => Some("dwc:identifiedBy"),
            "determinerID" | "determinerId" => Some("dwc:identifiedByID"),
            "fieldNumber" => Some("dwc:recordNumber"),
            "collEventID" | "collEventId" => Some("dwc:eventID"),
            _ => None,
        }
    }

    fn map_specimen_part_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "tissueID" | "tissueId" => Some("dwc:materialSampleID"),
            "barcodeID" | "barcodeId" => Some("dwc:otherCatalogNumbers"),
            "treatment" | "additionalTreatment" => Some("dwc:preparations"),
            "count" => Some("dwc:objectQuantity"),
            "dateTaken" => Some("dwc:eventDate"),
            "timeTaken" => Some("dwc:eventTime"),
            "remark" => Some("dwc:materialEntityRemarks"),
            _ => None,
        }
    }

    fn map_narrative_media_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "narrativeId" | "mediaId" => Some("dcterms:identifier"),
            _ => None,
        }
    }

    fn map_site_media_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "siteId" => Some("dwc:locationID"),
            "mediaId" => Some("dcterms:identifier"),
            _ => None,
        }
    }

    fn map_specimen_media_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "mediaId" => Some("dcterms:identifier"),
            _ => None,
        }
    }

    fn map_personnel_list_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "projectUuid" => Some("dwc:datasetID"),
            "personnelUuid" => Some("dwc:agentID"),
            _ => None,
        }
    }

    fn map_environment_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "eventID" | "eventId" => Some("dwc:eventID"),
            "notes" => Some("dwc:eventRemarks"),
            _ => None,
        }
    }

    fn map_mammal_attribute_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "sex" => Some("dwc:sex"),
            "age" | "lifeStage" => Some("dwc:lifeStage"),
            "reproductiveStage" => Some("dwc:reproductiveCondition"),
            "remark" => Some("dwc:occurrenceRemarks"),
            _ => None,
        }
    }

    fn map_bird_attribute_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "sex" => Some("dwc:sex"),
            "lifeStage" => Some("dwc:lifeStage"),
            "specimenRemark" => Some("dwc:occurrenceRemarks"),
            "habitatRemark" => Some("dwc:habitat"),
            _ => None,
        }
    }

    fn map_herp_attribute_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "sex" => Some("dwc:sex"),
            "age" | "lifeStage" => Some("dwc:lifeStage"),
            "remark" => Some("dwc:occurrenceRemarks"),
            _ => None,
        }
    }

    fn map_invertebrate_attribute_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "sex" => Some("dwc:sex"),
            "lifeStage" => Some("dwc:lifeStage"),
            "caste" => Some("dwc:caste"),
            "hostOrganism" => Some("dwc:associatedTaxa"),
            "remark" => Some("dwc:occurrenceRemarks"),
            _ => None,
        }
    }

    fn map_fossil_attribute_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "fossilType" => Some("dwc:materialEntityType"),
            "specimenDescription" => Some("dwc:materialEntityRemarks"),
            "sex" => Some("dwc:sex"),
            "ontogeneticStage" => Some("dwc:lifeStage"),
            "remark" => Some("dwc:materialEntityRemarks"),
            _ => None,
        }
    }

    /// Maps fish individual and lot records added in NAHPU schema v23.
    fn map_fish_attribute_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "sex" => Some("dwc:sex"),
            "lifeStage" => Some("dwc:lifeStage"),
            "individualCount" => Some("dwc:individualCount"),
            "remark" => Some("dwc:occurrenceRemarks"),
            _ => None,
        }
    }

    /// Maps lot individuals, exported as whole-organism material entities.
    fn map_specimen_individual_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "individualID" => Some("dwc:otherCatalogNumbers"),
            "remark" => Some("dwc:materialEntityRemarks"),
            _ => None,
        }
    }

    fn map_symbiont_detection_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "detectionRemark" => Some("dwc:occurrenceRemarks"),
            _ => None,
        }
    }

    fn map_symbiont_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "speciesID" | "speciesId" => Some("dwc:taxonID"),
            // `identifierID` is the pre-v25 name of `determinerID`.
            "determinerID" | "determinerId" | "identifierID" | "identifierId" => {
                Some("dwc:identifiedByID")
            }
            "collectorID" | "collectorId" => Some("dwc:recordedByID"),
            "dateDetermined" => Some("dwc:dateIdentified"),
            "determinationMethod" => Some("dwc:identificationType"),
            // `parasiteID` and `parasiteUuid` are the pre-v26 names.
            "symbiontID" | "symbiontId" | "parasiteID" | "parasiteId" => Some("dwc:catalogNumber"),
            "symbiontUuid" | "parasiteUuid" => Some("dwc:occurrenceID"),
            "count" => Some("dwc:individualCount"),
            "preparationMethod" | "treatment" => Some("dwc:preparations"),
            "lifeStage" => Some("dwc:lifeStage"),
            "dateCollected" => Some("dwc:eventDate"),
            "timeCollected" => Some("dwc:eventTime"),
            "detectionMethod" => Some("dwc:samplingProtocol"),
            "remark" => Some("dwc:occurrenceRemarks"),
            _ => None,
        }
    }

    fn map_event_media_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "eventID" | "eventId" => Some("dwc:eventID"),
            "mediaId" => Some("dcterms:identifier"),
            _ => None,
        }
    }

    fn map_event_associated_data_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "eventID" | "eventId" => Some("dwc:eventID"),
            "associatedDataId" => Some("dcterms:identifier"),
            _ => None,
        }
    }

    fn map_site_associated_data_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "siteId" => Some("dwc:locationID"),
            "associatedDataId" => Some("dcterms:identifier"),
            _ => None,
        }
    }

    fn map_specimen_associated_data_column(column_name: &str) -> Option<&'static str> {
        match column_name {
            "specimenUuid" => Some("dwc:occurrenceID"),
            "associatedDataId" => Some("dcterms:identifier"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DwcMapper;
    use crate::dwc::terms::TermRegistry;

    /// Prefixes the tabular mapper still writes as `dwc:` even though the term is
    /// published in another namespace.
    ///
    /// The bundle writers resolve every column through `TermRegistry`, so these appear in
    /// flat preset exports only. Changing them renames columns in saved user presets, so
    /// the migration is deliberately kept out of the bundle audit.
    const LEGACY_DWC_PREFIXED_TERMS: &[&str] = &["dwc:preferredAgentName"];

    #[test]
    fn mapped_dwc_terms_match_the_current_official_term_names() {
        let source_keys = [
            "project::name",
            "site::siteID",
            "site::projectUuid",
            "site::country",
            "site::islandGroup",
            "site::stateProvince",
            "site::county",
            "site::municipality",
            "site::locality",
            "site::remark",
            "site::habitatType",
            "geography::country",
            "geography::islandGroup",
            "geography::stateProvince",
            "geography::county",
            "geography::municipality",
            "geography::locality",
            "siteAttribute::habitatType",
            "siteAttribute::microhabitat",
            "coordinate::decimalLatitude",
            "coordinate::decimalLongitude",
            "coordinate::elevationInMeter",
            "coordinate::minimumDepthInMeters",
            "coordinate::maximumDepthInMeters",
            "coordinate::datum",
            "coordinate::uncertaintyInMeters",
            "coordinate::verbatimLatitude",
            "coordinate::verbatimLongitude",
            "coordinate::verbatimCoordinates",
            "coordinate::verbatimCoordinateSystem",
            "collEvent::startDate",
            "collEvent::startTime",
            "collEvent::primaryCollMethod",
            "collEvent::collMethodNotes",
            "collPersonnel::name",
            "collPersonnel::personnelId",
            "collMethod::method",
            "collMethod::notes",
            "taxonomy::id",
            "taxonomy::taxonClass",
            "taxonomy::taxonOrder",
            "taxonomy::taxonFamily",
            "taxonomy::genus",
            "taxonomy::specificEpithet",
            "taxonomy::authors",
            "taxonomy::commonName",
            "taxonomy::notes",
            "specimen::uuid",
            "specimen::speciesID",
            "specimen::iDMethod",
            "specimen::taxonGroup",
            "specimen::trapType",
            "specimen::coordinateID",
            "specimen::fieldNumber",
            "specimen::determinerID",
            "specimenPart::barcodeID",
            "specimenPart::tissueID",
            "specimenPart::count",
            "specimenPart::remark",
            "weather::notes",
            "mammalAttribute::sex",
            "mammalAttribute::age",
            "mammalAttribute::lifeStage",
            "mammalAttribute::reproductiveStage",
            "mammalAttribute::remark",
            "birdAttribute::habitatRemark",
            "birdAttribute::lifeStage",
            "birdAttribute::specimenRemark",
            "herpAttribute::lifeStage",
            "invertebrateAttribute::lifeStage",
            "invertebrateAttribute::caste",
            "fossilAttribute::ontogeneticStage",
        ];

        for source_key in source_keys {
            let Some(term) = DwcMapper::get_dwc_term_for_source_key(source_key) else {
                panic!("expected a mapping for {source_key}");
            };
            if LEGACY_DWC_PREFIXED_TERMS.contains(&term) {
                continue;
            }
            assert!(
                TermRegistry::is_registered_prefixed(term),
                "{term} is not a registered standard term"
            );
        }
    }

    #[test]
    fn unsupported_legacy_terms_are_not_emitted() {
        for source_key in [
            "project::description",
            "project::location",
            "taxonomy::citesStatus",
            "taxonomy::redListCategory",
            "taxonomy::countryStatus",
            "fossilSite::stratigraphyRemark",
            "fossilSite::sedimentologyRemark",
        ] {
            assert_eq!(DwcMapper::get_dwc_term_for_source_key(source_key), None);
        }
    }

    #[test]
    fn v17_and_relation_tables_are_routed_to_exact_terms() {
        for (source_key, expected) in [
            ("fossilSite::siteID", "dwc:locationID"),
            ("fossilSite::formation", "dwc:formation"),
            (
                "fossilSite::narrowerGeologicStage",
                "dwc:latestAgeOrHighestStage",
            ),
            (
                "fossilSite::broaderGeologicStage",
                "dwc:earliestAgeOrLowestStage",
            ),
            ("coordinate::nameId", "dwc:locationID"),
            ("personnel::orcid", "dwc:agentID"),
            ("personnel::name", "dwc:preferredAgentName"),
            ("personnel::notes", "dwc:agentRemarks"),
            ("taxonomy::kingdom", "dwc:kingdom"),
            ("taxonomy::phylum", "dwc:phylum"),
            ("taxonomy::taxonRank", "dwc:taxonRank"),
            ("taxonomy::subspecificEpithet", "dwc:infraspecificEpithet"),
            (
                "specimen::iDConfidence",
                "dwc:identificationVerificationStatus",
            ),
            ("specimen::determiner", "dwc:identifiedBy"),
            ("specimen::determinerID", "dwc:identifiedByID"),
            ("herpAttribute::specimenUuid", "dwc:occurrenceID"),
            ("invertebrateAttribute::hostOrganism", "dwc:associatedTaxa"),
            (
                "fossilAttribute::specimenDescription",
                "dwc:materialEntityRemarks",
            ),
            ("symbiontDetection::specimenUuid", "dwc:occurrenceID"),
            ("symbiont::symbiontUuid", "dwc:occurrenceID"),
            ("symbiont::symbiontID", "dwc:catalogNumber"),
            ("symbiont::count", "dwc:individualCount"),
            ("symbiont::determinerID", "dwc:identifiedByID"),
            ("symbiont::identifierID", "dwc:identifiedByID"),
            ("symbiont::collectorID", "dwc:recordedByID"),
            ("symbiont::dateDetermined", "dwc:dateIdentified"),
            ("symbiont::determinationMethod", "dwc:identificationType"),
            ("symbiont::detectionMethod", "dwc:samplingProtocol"),
            // Source keys saved before v26.
            ("parasiteDetection::specimenUuid", "dwc:occurrenceID"),
            ("parasite::parasiteUuid", "dwc:occurrenceID"),
            ("parasite::parasiteID", "dwc:catalogNumber"),
            ("eventMedia::eventID", "dwc:eventID"),
            ("eventAssociatedData::eventID", "dwc:eventID"),
            ("siteAssociatedData::siteId", "dwc:locationID"),
            ("specimenAssociatedData::specimenUuid", "dwc:occurrenceID"),
            ("personnelList::personnelUuid", "dwc:agentID"),
            ("site::islandGroup", "dwc:islandGroup"),
            ("geography::islandGroup", "dwc:islandGroup"),
            ("geography::locality", "dwc:verbatimLocality"),
            ("siteAttribute::habitatDescription", "dwc:habitat"),
            ("mammalAttribute::lifeStage", "dwc:lifeStage"),
            ("birdAttribute::lifeStage", "dwc:lifeStage"),
            ("herpAttribute::lifeStage", "dwc:lifeStage"),
            ("invertebrateAttribute::lifeStage", "dwc:lifeStage"),
            ("invertebrateAttribute::caste", "dwc:caste"),
            ("fossilAttribute::ontogeneticStage", "dwc:lifeStage"),
            ("fishAttribute::specimenUuid", "dwc:occurrenceID"),
            ("fishAttribute::lifeStage", "dwc:lifeStage"),
            ("fishAttribute::individualCount", "dwc:individualCount"),
            (
                "specimenIndividual::individualID",
                "dwc:otherCatalogNumbers",
            ),
            ("specimenIndividual::remark", "dwc:materialEntityRemarks"),
        ] {
            assert_eq!(
                DwcMapper::get_dwc_term_for_source_key(source_key),
                Some(expected),
                "unexpected mapping for {source_key}",
            );
            assert!(
                LEGACY_DWC_PREFIXED_TERMS.contains(&expected)
                    || TermRegistry::is_registered_prefixed(expected),
                "{expected} must be a registered standard term",
            );
        }

        assert_eq!(
            DwcMapper::get_dwc_term_for_source_key("media::uri"),
            Some("dcterms:identifier"),
        );
    }

    #[test]
    fn geography_and_legacy_site_keys_resolve_to_the_same_terms() {
        // Nahpu v21 moved these columns from `site` to the shared `geography`
        // table. Both spellings must resolve identically so records exported
        // before the move keep their Darwin Core headers.
        for column in [
            "country",
            "islandGroup",
            "stateProvince",
            "county",
            "municipality",
            "locality",
        ] {
            let legacy = DwcMapper::get_dwc_term_for_source_key(&format!("site::{column}"));
            let current = DwcMapper::get_dwc_term_for_source_key(&format!("geography::{column}"));
            assert!(current.is_some(), "geography::{column} must be mapped");
            assert_eq!(
                current, legacy,
                "geography::{column} must match site::{column}"
            );
        }

        // Columns that stayed on `site` must not answer under `geography`.
        for column in ["siteID", "projectUuid", "remark", "habitatType"] {
            assert_eq!(
                DwcMapper::get_dwc_term_for_source_key(&format!("geography::{column}")),
                None,
                "geography::{column} is not a geography column",
            );
        }
    }

    #[test]
    fn supports_schema_acronyms_and_legacy_aliases() {
        for (source_key, expected) in [
            ("site::siteID", "dwc:locationID"),
            ("coordinate::siteID", "dwc:locationID"),
            ("collPersonnel::eventID", "dwc:eventID"),
            ("collMethod::eventID", "dwc:eventID"),
            ("collEffort::eventID", "dwc:eventID"),
            ("collEffort::method", "dwc:samplingProtocol"),
            ("specimen::speciesID", "dwc:taxonID"),
            ("specimen::collEventID", "dwc:eventID"),
            ("specimenPart::tissueID", "dwc:materialSampleID"),
            ("site::siteId", "dwc:locationID"),
            ("specimen::speciesId", "dwc:taxonID"),
            ("specimenPart::tissueId", "dwc:materialSampleID"),
            ("event::id", "dwc:eventID"),
        ] {
            assert_eq!(
                DwcMapper::get_dwc_term_for_source_key(source_key),
                Some(expected)
            );
        }
    }

    #[test]
    fn measurement_sources_expand_to_unsuffixed_measurement_or_fact_columns() {
        let mapping = DwcMapper::get_dwc_mapping_for_source_key("mammalAttribute::tailLength")
            .expect("tail length should be mapped");
        assert_eq!(
            mapping.headers,
            vec![
                "dwc:measurementType",
                "dwc:measurementValue",
                "dwc:measurementUnit",
            ]
        );
        assert_eq!(mapping.measurement_type, Some("tail length"));
        assert_eq!(mapping.measurement_unit, Some("mm"));
    }

    #[test]
    fn bird_beak_colors_are_measurement_or_fact_values() {
        for (source_key, measurement_type) in [
            ("birdAttribute::maxillaColor", "maxilla color"),
            ("birdAttribute::maxillaHex", "maxilla color hex"),
            ("birdAttribute::mandibleColor", "mandible color"),
            ("birdAttribute::mandibleHex", "mandible color hex"),
        ] {
            let mapping = DwcMapper::get_dwc_mapping_for_source_key(source_key)
                .expect("bird beak color should be mapped");
            assert_eq!(mapping.measurement_type, Some(measurement_type));
            assert_eq!(mapping.measurement_unit, None);
        }
    }

    #[test]
    fn invertebrate_measurements_declare_units() {
        for (source_key, measurement_type, unit) in [
            ("invertebrateAttribute::headWidth", "head width", "mm"),
            (
                "arthropodAttribute::ambientTemperature",
                "ambient temperature",
                "°C",
            ),
            (
                "arthropodAttribute::dissolvedOxygen",
                "dissolved oxygen",
                "mg/L",
            ),
            ("arthropodAttribute::flowVelocity", "flow velocity", "m/s"),
        ] {
            let mapping = DwcMapper::get_dwc_mapping_for_source_key(source_key)
                .expect("invertebrate measurement should be mapped");
            assert_eq!(mapping.measurement_type, Some(measurement_type));
            assert_eq!(mapping.measurement_unit, Some(unit));
        }
    }

    #[test]
    fn v19_environment_and_legacy_sources_share_measurements() {
        for (canonical, legacy, measurement_type, unit) in [
            (
                "environment::ambientTemperature",
                "arthropodAttribute::ambientTemperature",
                "ambient temperature",
                Some("°C"),
            ),
            (
                "environment::ambientHumidity",
                "weather::ambientHumidity",
                "ambient humidity",
                Some("%"),
            ),
            (
                "environment::dissolvedOxygen",
                "arthropodAttribute::dissolvedOxygen",
                "dissolved oxygen",
                Some("mg/L"),
            ),
        ] {
            let current = DwcMapper::get_dwc_mapping_for_source_key(canonical)
                .expect("v19 environment measurement should be mapped");
            let old = DwcMapper::get_dwc_mapping_for_source_key(legacy)
                .expect("legacy environment measurement should be mapped");
            assert_eq!(current.measurement_type, Some(measurement_type));
            assert_eq!(current.measurement_unit, unit);
            assert_eq!(old.measurement_type, current.measurement_type);
            assert_eq!(old.measurement_unit, current.measurement_unit);
        }

        let cloud_cover = DwcMapper::get_dwc_mapping_for_source_key("environment::cloudCover")
            .expect("cloud cover should be mapped");
        assert_eq!(cloud_cover.measurement_unit, Some("okta"));
        let canopy_cover = DwcMapper::get_dwc_mapping_for_source_key("siteAttribute::canopyCover")
            .expect("canopy cover should be mapped");
        assert_eq!(canopy_cover.measurement_unit, None);
    }

    #[test]
    fn legacy_foot_color_and_canonical_toe_color_share_a_mapping() {
        for source_key in ["birdAttribute::toeColor", "birdAttribute::footColor"] {
            let mapping = DwcMapper::get_dwc_mapping_for_source_key(source_key)
                .expect("toe color should be mapped");
            assert_eq!(mapping.measurement_type, Some("toe color"));
        }
    }

    #[test]
    fn legacy_attribute_names_resolve_to_the_canonical_mapping() {
        for (legacy, canonical) in [
            (
                "mammalMeasurement::tailLength",
                "mammalAttribute::tailLength",
            ),
            ("avianMeasurement::wingspan", "birdAttribute::wingspan"),
            ("herpMeasurement::svl", "herpAttribute::svl"),
        ] {
            assert_eq!(
                DwcMapper::get_dwc_mapping_for_source_key(legacy),
                DwcMapper::get_dwc_mapping_for_source_key(canonical)
            );
        }
    }

    #[test]
    fn preparator_is_an_agent_not_a_preparation_method() {
        assert_eq!(
            DwcMapper::get_dwc_term_for_source_key("specimen::preparatorID"),
            None
        );
        assert_eq!(
            DwcMapper::get_dwc_term_for_source_key("specimenPart::treatment"),
            Some("dwc:preparations")
        );
    }

    #[test]
    fn relationship_and_ambiguous_fields_are_not_forced_into_direct_terms() {
        for source_key in [
            "symbiont::specimenUuid",
            "symbiont::interactionType",
            "specimenPart::pmi",
            "narrative::narrative",
        ] {
            assert_eq!(
                DwcMapper::get_dwc_term_for_source_key(source_key),
                None,
                "{source_key} should remain an explicit NAHPU field",
            );
        }
    }

    #[test]
    fn weight_measurements_declare_their_dynamic_unit_sources() {
        for (source, unit_source) in [
            ("mammalAttribute::weight", "mammalAttribute::weightUnit"),
            ("birdAttribute::weight", "birdAttribute::weightUnit"),
            ("herpAttribute::weight", "herpAttribute::weightUnit"),
            ("fossilAttribute::weight", "fossilAttribute::weightUnit"),
            ("fishAttribute::weight", "fishAttribute::weightUnit"),
            ("fishAttribute::minWeight", "fishAttribute::weightUnit"),
            ("fishAttribute::maxWeight", "fishAttribute::weightUnit"),
            (
                "specimenIndividual::weight",
                "specimenIndividual::weightUnit",
            ),
        ] {
            let mapping =
                DwcMapper::get_dwc_mapping_for_source_key(source).expect("weight should be mapped");
            assert_eq!(mapping.measurement_unit_source, Some(unit_source));
        }
    }
}

#[cfg(test)]
mod schema_audit;
