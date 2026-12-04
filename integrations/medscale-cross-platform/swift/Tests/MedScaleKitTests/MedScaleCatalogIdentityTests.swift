import XCTest
@testable import MedScaleKit

final class MedScaleCatalogIdentityTests: XCTestCase {
    func testVersionAndSafetyDisclaimer() {
        XCTAssertEqual(medScaleKitVersion, "0.1.0")
        XCTAssertTrue(clinicalSafetyDisclaimer.lowercased().contains("not cleared or approved"))
    }

    func testDerivesIdentityAndQualification() {
        let ident = MedScaleCatalogHelper.deriveIdentity("OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M")
        XCTAssertEqual(ident.medscaleCatalogID, "medscale/anatomy-medium-209m")
        XCTAssertEqual(ident.displayName, "MedScale Anatomy Medium — 209M")

        let privacyIdent = MedScaleCatalogHelper.deriveIdentity("OpenMed/privacy-filter-multilingual-v2")
        XCTAssertEqual(privacyIdent.medscaleCatalogID, "medscale/privacy-filter-multilingual-v2")
        XCTAssertEqual(privacyIdent.displayName, "MedScale Privacy Filter Multilingual v2")

        let clinIdent = MedScaleCatalogHelper.deriveIdentity("OpenMed/OpenMed-ClinicalNER-BiomedBERTFull-110M")
        XCTAssertEqual(clinIdent.medscaleCatalogID, "medscale/clinical-ner-biomedbertfull-110m")

        let desc = MedScaleCatalogHelper.describeCatalogModel(
            sourceRepoID: "OpenMed/OpenMed-NER-AnatomyDetect-BioClinical-108M",
            formats: ["onnx"],
            license: "apache-2.0",
            task: "token-classification"
        )
        XCTAssertEqual(desc.qualification.highestTier, "entity_f1_benchmarked")
        XCTAssertTrue(desc.provenance.contains("does not claim original authorship"))

        let q = MedScaleCatalogHelper.qualifyCatalogEntry(
            sourceRepoID: "OpenMed/OpenMed-NER-AnatomyDetect-BioClinical-108M",
            formats: ["onnx"],
            license: "apache-2.0",
            task: "token-classification"
        )
        XCTAssertEqual(q.highestTier, "entity_f1_benchmarked")
        XCTAssertEqual(q.executionStatus, "DISCOVERABLE")
        XCTAssertEqual(q.runtimeCompatibility, "expected_runnable")

        let prov = MedScaleCatalogHelper.formatProvenance(
            sourceRepoID: ident.sourceRepoID,
            sourcePublisher: ident.sourcePublisher,
            license: "apache-2.0"
        )
        XCTAssertTrue(prov.contains("does not claim original authorship"))
    }
}
