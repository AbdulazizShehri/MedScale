# MedScale Go REST Client

Dependency-light Go client for the MedScale REST service. It is built entirely on
the standard library (`net/http`) with **no third-party dependencies**, and it
tracks the operations and request schemas published in the committed OpenAPI
spec (`docs/api/openapi.json`).

- Typed request structs for every JSON request, typed structs for stable JSON
  responses, and an incremental typed decoder for the NDJSON endpoint.
- Enum-like typed string constants for the de-identification method, PII
  language, aggregation strategy, privacy policy, and job status.
- A configurable base URL and injectable `*http.Client`.
- A `context.Context` on every call for cancellation and deadlines.
- Non-2xx responses surfaced as a typed `*APIError` carrying the service error
  envelope (`code`, `message`, `details`, `request_id`).
- Bounded buffered responses, bounded stream events, redirects disabled by
  default, and HTTPS required for non-loopback hosts so clinical text and
  service credentials are not silently exposed in transit.

## Clinical & Data Boundary Disclaimer

- **Non-diagnostic & not cleared:** `medscale-sdk-go` (`0.1.0`) provides assistive review and local workflow transport. It is **not** cleared or approved for autonomous diagnosis, treatment decisions, or production clinical deployment.
- **Synthetic / authorized scope:** Default qualification tracks use synthetic or authorized non-identifiable data only.
- **Catalog truth:** `QualifyCatalogEntry` and `FormatCatalogProvenance` distinguish listed catalog entries from tested or benchmarked models and preserve immutable upstream source attribution.

## Install

Workflow transport methods (`WorkflowPreflight`, `WorkflowPreview`,
`WorkflowStatus`, `WorkflowSubmitReceipt`, `WorkflowCancel`) return metadata-only
`JSONObject` responses. They do not verify a receipt, grant reviewer authority,
poll or automatically retry. The server's explicitly enabled custody service
owns authority, state comparisons and durable idempotency. Cancellation records
intent; a transport failure may leave the commit result unknown. Dedicated
governed clients add strict workflow parsing and bounded polling separately.

```bash
go get github.com/AbdulazizShehri/MedScale/integrations/medscale-sdk-go
```

Import it as `medscale`:

```go
import medscale "github.com/AbdulazizShehri/MedScale/integrations/medscale-sdk-go"
```

## Usage

```go
package main

import (
	"context"
	"fmt"
	"log"

	medscale "github.com/AbdulazizShehri/MedScale/integrations/medscale-sdk-go"
)

func main() {
	client, err := medscale.New("http://localhost:8080")
	if err != nil {
		log.Fatal(err)
	}
	ctx := context.Background()

	// Liveness / readiness.
	health, err := client.Health(ctx)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println("service:", health.Service, "status:", health.Status)

	// Analyze clinical text.
	strategy := medscale.AggregationSimple
	confidence := 0.25
	analysis, err := client.Analyze(ctx, medscale.AnalyzeRequest{
		Text:                "Patient started imatinib for CML.",
		ModelName:           "disease_detection_superclinical",
		ConfidenceThreshold: &confidence,
		AggregationStrategy: &strategy,
		KeepAlive:           "5m",
	})
	if err != nil {
		log.Fatal(err)
	}
	for _, e := range analysis.Entities {
		fmt.Printf("%s (%s) %.2f\n", e.Text, e.Label, e.Confidence)
	}

	// Extract PII.
	pii, err := client.ExtractPII(ctx, medscale.PIIExtractRequest{
		Text: "Paciente: Maria Garcia, DNI: 12345678Z",
		Lang: medscale.LangES,
	})
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println("pii spans:", len(pii.Entities))

	// De-identify, keeping the reversible mapping.
	deid, err := client.Deidentify(ctx, medscale.PIIDeidentifyRequest{
		Text:        "Paciente: Maria Garcia, DNI: 12345678Z",
		Method:      medscale.MethodMask,
		Lang:        medscale.LangES,
		KeepMapping: true,
	})
	if err != nil {
		log.Fatal(err)
	}
	if deid.DeidentifiedText != "" {
		fmt.Println(deid.DeidentifiedText) // Python FastAPI service
	} else {
		fmt.Println(deid.RedactedText) // Rust `medscale serve`
	}

	// Read one bounded, minimum-necessary Journey resource page.
	facts, err := client.JourneyResources(ctx, medscale.JourneyResourceQuery{
		ResourceType: medscale.JourneyFact,
		Purpose:      "care_review",
		First:        20,
		Fields:       []string{"subject_id", "concept", "assertion"},
	})
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println("journey state:", facts.State, "facts:", len(facts.Resources))

	// Evaluate a bounded fixed-option decision. Non-success states remain typed.
	decision, err := client.Decision(ctx, medscale.FixedOptionDecisionRequest{
		Mode:      medscale.DecisionFixedChoice,
		InputText: "Synthetic review priority is urgent.",
		Options:   []string{"urgent", "routine"},
	})
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println("decision state:", decision.State, "choice:", decision.Choice)

	// The same route accepts an OpenAI-compatible Decisions body and answers
	// in that shape. Model must name the model the service decides with.
	answers, err := client.OpenAIDecisions(ctx, medscale.OpenAIDecisionsRequest{
		Model: "medscale/deterministic-fixed-option",
		Input: "Synthetic review priority is urgent.",
		Questions: []medscale.JSONObject{
			{"type": "predicate", "name": "urgent"},
		},
	})
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println("answers:", len(answers.Answers), "review:", answers.MedScale["review"])

	// Inspect loaded models and unload one.
	loaded, err := client.LoadedModels(ctx)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println("warm models:", loaded.WarmModels)

	if _, err := client.UnloadModels(ctx, medscale.ModelUnloadRequest{
		ModelName: "disease_detection_superclinical",
	}); err != nil {
		log.Fatal(err)
	}
	// Or unload everything inactive:
	// client.UnloadModels(ctx, medscale.ModelUnloadRequest{All: true})
}
```

### Custom `*http.Client`

Provide your own client for timeouts, transports, or test doubles:

```go
hc := &http.Client{Timeout: 30 * time.Second}
client, err := medscale.New("http://localhost:8080", medscale.WithHTTPClient(hc))
```

The SDK copies the supplied client's public configuration without copying its
internal synchronization state. If `CheckRedirect` is nil, redirects remain
disabled. A non-nil redirect policy is treated as an explicit override; take
particular care with 307/308 responses because Go may resend POST bodies that
contain clinical text or service credentials.

### Streaming and batch jobs

```go
// Incrementally consume the NDJSON stream of PII events.
stream, err := client.ExtractPIIStream(ctx, medscale.PIIExtractStreamRequest{
	Text:      longClinicalNote,
	ChunkSize: 2048,
})
if err != nil {
	log.Fatal(err)
}
defer stream.Close()
for stream.Next() {
	event := stream.Event()
	fmt.Println(event.Type)
}
if err := stream.Err(); err != nil {
	log.Fatal(err)
}

// Submit a batch de-identification job and poll it.
// Document IDs are echoed by the service, so keep them free of PHI.
job, err := client.CreateJob(ctx, medscale.DeidentifyJobRequest{
	Documents: []medscale.DeidentifyJobDocument{{ID: "note-1", Text: note}},
	Method:    medscale.MethodMask,
})
status, err := client.GetJob(ctx, job.ID)
```

Long de-identification requests can also be consumed incrementally:

```go
stream, err := client.DeidentifyStream(ctx, medscale.PIIDeidentifyStreamRequest{
	Text:      longClinicalNote,
	Method:    medscale.MethodMask,
	ChunkSize: 2048,
})
if err != nil {
	log.Fatal(err)
}
defer stream.Close()
for stream.Next() {
	event := stream.Event()
	if event.Type == "chunk" {
		consumeRedactedText(event.RedactedText)
	}
}
if err := stream.Err(); err != nil {
	log.Fatal(err)
}
```

## Error handling

Every non-2xx response is returned as a typed `*APIError`. It preserves the HTTP
status code and a valid JSON service error envelope with non-empty
`error.code` and `error.message`, including any `error.details`. If an upstream
proxy returns an empty, oversized, wrongly typed, or malformed body, the client
returns a synthetic `http_error` with nil details and does not retain that body;
the body may contain raw clinical text or credentials.

The default `error` string contains only the HTTP status. It deliberately omits
the service message and details so routine error logging does not copy possible
clinical text. Inspect the typed envelope explicitly only where that data can be
handled safely.

```go
_, err := client.Deidentify(ctx, medscale.PIIDeidentifyRequest{
	Text:   "   ",
	Method: medscale.MethodMask,
})
if apiErr, ok := medscale.AsAPIError(err); ok {
	fmt.Println("status:", apiErr.StatusCode)
	fmt.Println("code:", apiErr.Code())
	fmt.Println("request ID:", apiErr.Envelope.Error.RequestID)
	// Inspect Message and Details only inside a PHI-approved handling path.
}
```

## Transport safety and response limits

Buffered JSON success responses are limited to 64 MiB by default. Configure a
different positive limit with `WithMaxResponseBodyBytes`. The NDJSON endpoint is
not buffered as a whole; each decoded event is limited to 4 MiB by default and
can be configured with `WithMaxStreamEventBytes`.

Cleartext HTTP is accepted for loopback hosts such as `localhost`, `127.0.0.1`,
and `::1`. Non-loopback services must use HTTPS. If transport security is
provided outside the application on a trusted, isolated network, callers can
make the cleartext exception explicit with `WithInsecureHTTP()`; never use that
option across an untrusted network.

Redirects are disabled by default, including when a custom `*http.Client` has a
nil `CheckRedirect`. This prevents POST bodies containing clinical text or a
SMART private key from being forwarded to a redirect target. Only provide a
non-nil redirect policy when that forwarding behavior is deliberate.

## Endpoint coverage

> **Loopback Rust server (`medscale serve`) vs. optional Python REST service (`medscale_clinical.service`):**
> Native `medscale serve` implements `GET /healthz` (`/health`, `/livez`), `GET /readyz`, `GET /models/loaded`,
> **Rust `medscale serve` route behavior note**: On the loopback Rust HTTP server (`medscale serve`), `POST /pii/deidentify`, `POST /pii/extract`, and `POST /pii/extract/stream` dispatch to `privacy_v4_deidentify` (returning `{ redacted_text, detected_spans, ... }`, so `Deidentify` populates `RedactedText` rather than Python FastAPI's `DeidentifiedText`, and `ExtractPII` `{ text, entities }` is empty), and `POST /cohort/resolve` dispatches to `clinical_v4` analyze (returning summary/entity fields rather than `{ patients }` expected by `ResolveCohort`). Go callers targeting Rust `medscale serve` should read `RedactedText` on `Deidentify` and use `Health`, `Skills`, and `Analyze` compatibly, or run the Python FastAPI service (`medscale-clinical-evidence[service,interop]`) for `DeidentifiedText` and `ExtractPII` schema compatibility (note: Go `CohortResolveResponse` exposes `SchemaVersion`, `Advisory`, `PatientIDs`, `Evidence`, and `Provenance` only, omitting the Python service's `review_required` and `warnings` fields).
>
> `GET /v1/skills`, `POST /v1/skills/execute`, `POST /v1/privacy/deidentify` (`/pii/deidentify`, `/pii/extract`),
> `POST /pii/deidentify/stream` (`/pii/extract/stream`), `POST /v1/clinical/analyze` (`/analyze`, `/ground`, `/brief`, `/cohort/resolve`),
> `POST /v1/agent/govern`, and `/v1/workflows/{preflight,preview,status,review-receipts,cancel}` (`14` handlers).
> Additional FastAPI / workflow routes covered in `client.go` (such as `/privacy-gateway/complete`, `/models/unload`, `/v1/decisions`, `/v1/systemone`, `/v1/journey/resources`, `/jobs`, `/fhir/smart-backend/ingestions`, plus `/v1/skills`, `/v1/agent/govern`, and `/v1/workflows/*`) target either the Python FastAPI service or governed workflow extensions (`medscale serve` returns `404` for Python-only endpoints).

| Method | Endpoint |
| --- | --- |
| `Analyze` | `POST /analyze` |
| `Ground` | `POST /ground` |
| `ExtractPII` | `POST /pii/extract` |
| `ExtractPIIStream` | `POST /pii/extract/stream` |
| `Deidentify` | `POST /pii/deidentify` |
| `DeidentifyStream` | `POST /pii/deidentify/stream` |
| `PrivacyGateway` | `POST /privacy-gateway/complete` |
| `Health` | `GET /health` |
| `Livez` | `GET /livez` |
| `Readyz` | `GET /readyz` |
| `JourneyResources` | `GET /v1/journey/resources` |
| `LoadedModels` | `GET /models/loaded` |
| `UnloadModels` | `POST /models/unload` |
| `CreateJob` | `POST /jobs` |
| `GetJob` | `GET /jobs/{job_id}` |
| `StartSMARTBackendIngestion` | `POST /fhir/smart-backend/ingestions` |
| `StartSMARTBackendIngestionWithIdempotencyKey` | `POST /fhir/smart-backend/ingestions` with `Idempotency-Key` |
| `SMARTBackendIngestionStatus` | `GET /fhir/smart-backend/ingestions/{job_id}` |
| `SMARTBackendIngestionSummary` | `GET /fhir/smart-backend/ingestions/{job_id}/summary` |

Client contract and schema alignment tests (`client_test.go`, including custom
`UnmarshalJSON`, carrier-route coverage, and loopback/HTTPS transport guards) run via `go test`:

```bash
cd integrations/medscale-sdk-go
go vet ./...
go test -v -race ./...
gofmt -l .   # must print nothing
```

The module is pure Go with no cgo. On toolchains where the host linker rejects
the default external link (for example a Homebrew Go build paired with a newer
Xcode linker), build and test with the internal linker: `CGO_ENABLED=0 go test ./...`.
