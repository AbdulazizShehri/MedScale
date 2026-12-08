package medscale_test

import (
	"bufio"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	medscale "github.com/AbdulazizShehri/MedScale/integrations/medscale-sdk-go"
)

func TestDeriveCatalogIdentityCanonicalParity(t *testing.T) {
	manifestPath := filepath.Join("..", "..", "third_party", "medscale-model-catalog-v3", "models.jsonl")
	f, err := os.Open(manifestPath)
	if err != nil {
		t.Fatalf("open %s: %v", manifestPath, err)
	}
	defer f.Close()

	scanner := bufio.NewScanner(f)
	scanner.Buffer(make([]byte, 0, 64*1024), 4*1024*1024)

	aliases := make(map[string]struct{}, 2266)
	names := make(map[string]struct{}, 2266)
	var canonical strings.Builder
	count := 0

	for scanner.Scan() {
		line := strings.TrimSpace(scanner.Text())
		if line == "" {
			continue
		}
		var row struct {
			RepoID string `json:"repo_id"`
		}
		if err := json.Unmarshal([]byte(line), &row); err != nil {
			t.Fatalf("decode row %d: %v", count+1, err)
		}
		id := medscale.DeriveCatalogIdentity(row.RepoID)
		if !strings.HasPrefix(id.MedScaleCatalogID, "medscale/") {
			t.Fatalf("unexpected catalog id: %q", id.MedScaleCatalogID)
		}
		if !strings.HasPrefix(id.DisplayName, "MedScale ") {
			t.Fatalf("unexpected display name: %q", id.DisplayName)
		}
		if _, dup := aliases[id.MedScaleCatalogID]; dup {
			t.Fatalf("duplicate catalog id: %q", id.MedScaleCatalogID)
		}
		if _, dup := names[id.DisplayName]; dup {
			t.Fatalf("duplicate display name: %q", id.DisplayName)
		}
		aliases[id.MedScaleCatalogID] = struct{}{}
		names[id.DisplayName] = struct{}{}
		fmt.Fprintf(&canonical, "%s\t%s\t%s\n", id.SourceRepoID, id.MedScaleCatalogID, id.DisplayName)
		count++
	}
	if err := scanner.Err(); err != nil {
		t.Fatalf("scan: %v", err)
	}
	if count != 2266 {
		t.Fatalf("expected 2266 rows, got %d", count)
	}
	sum := sha256.Sum256([]byte(canonical.String()))
	got := hex.EncodeToString(sum[:])
	const expected = "4ff5eb3ad3d74f3132fa11f707e8f8b09110d80b675ff8185cca0b23b02bd648"
	if got != expected {
		t.Fatalf("canonical sha256 mismatch: got %s want %s", got, expected)
	}

	sampleRepo := "OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M"
	prov := medscale.FormatCatalogProvenance(
		sampleRepo,
		strings.SplitN(sampleRepo, "/", 2)[0],
		"apache-2.0",
	)
	if !strings.Contains(prov, "does not claim original authorship") {
		t.Fatalf("unexpected provenance: %q", prov)
	}
	if medscale.SDKVersion != "0.1.0" {
		t.Fatalf("expected SDKVersion 0.1.0, got %q", medscale.SDKVersion)
	}
	if !strings.Contains(strings.ToLower(medscale.ClinicalSafetyDisclaimer), "not cleared or approved") {
		t.Fatalf("unexpected disclaimer: %q", medscale.ClinicalSafetyDisclaimer)
	}
	q := medscale.QualifyCatalogEntry(
		"OpenMed/OpenMed-NER-AnatomyDetect-ElectraMed-33M-v1-onnx-android",
		[]string{"onnx"},
		"apache-2.0",
		"token-classification",
	)
	if q.HighestTier != "runtime_compatible" || q.ExecutionStatus != "DISCOVERABLE" {
		t.Fatalf("unexpected qualification posture: %+v", q)
	}
	for _, lic := range []string{"mpl-2.0", "bsd-3-clause"} {
		gated := medscale.QualifyCatalogEntry(
			"OpenMed/OpenMed-NER-AnatomyDetect-ElectraMed-33M-v1-onnx-android",
			[]string{"onnx"},
			lic,
			"token-classification",
		)
		if gated.RightsPermissive || gated.ExecutionStatus != "RIGHTS_PENDING" {
			t.Fatalf("expected non-allowlisted license %s to be RIGHTS_PENDING, got %+v", lic, gated)
		}
	}
	summary := medscale.DescribeCatalogModel(
		"OpenMed/OpenMed-ZeroShot-NER-Anatomy-Medium-209M",
		[]string{"onnx"},
		"apache-2.0",
		"zero-shot-ner",
	)
	if summary.Identity.MedScaleCatalogID != "medscale/anatomy-medium-209m" || summary.Provenance == "" {
		t.Fatalf("unexpected described model summary: %+v", summary)
	}
}
