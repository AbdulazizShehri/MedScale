package medscale_test

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"math"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	medscale "github.com/AbdulazizShehri/MedScale/integrations/medscale-sdk-go"
)

func ptrFloat(v float64) *float64 { return &v }
func ptrInt(v int) *int           { return &v }

// newServer returns a test server whose handler asserts the request and writes
// the provided response, plus a client pointed at it.
func newServer(t *testing.T, handler http.HandlerFunc) (*medscale.Client, *httptest.Server) {
	t.Helper()
	srv := httptest.NewServer(handler)
	t.Cleanup(srv.Close)
	client, err := medscale.New(srv.URL)
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	return client, srv
}

func decodeBody(t *testing.T, r *http.Request, out any) {
	t.Helper()
	body, err := io.ReadAll(r.Body)
	if err != nil {
		t.Fatalf("read request body: %v", err)
	}
	if err := json.Unmarshal(body, out); err != nil {
		t.Fatalf("decode request body: %v (%s)", err, body)
	}
}

type roundTripFunc func(*http.Request) (*http.Response, error)

func (fn roundTripFunc) RoundTrip(req *http.Request) (*http.Response, error) {
	return fn(req)
}

func TestWorkflowTransportBindingsAreExplicitAndDoNotRetry(t *testing.T) {
	state := "sha256:" + strings.Repeat("b", 64)
	key := "req_" + strings.Repeat("2", 32)
	ref := medscale.GovernedWorkflowReference{
		SchemaVersion: "medscale.service.workflow_request.v1",
		RunID:         "run_" + strings.Repeat("1", 32), WorkflowID: "workflow:test.example/review",
		ActionDigest:        "sha256:" + strings.Repeat("a", 64),
		ExpectedStateDigest: &state, RequestID: &key,
	}
	mutation := medscale.GovernedWorkflowMutation{
		SchemaVersion: ref.SchemaVersion, RunID: ref.RunID, WorkflowID: ref.WorkflowID,
		ActionDigest: ref.ActionDigest, ExpectedStateDigest: state, RequestID: key,
	}
	review := medscale.GovernedWorkflowReview{
		SchemaVersion: ref.SchemaVersion, RunID: ref.RunID, WorkflowID: ref.WorkflowID,
		ActionDigest: ref.ActionDigest, ExpectedStateDigest: state, RequestID: key,
		Receipt: medscale.JSONObject{"schema_version": "synthetic-expired-refusal-vector"},
	}
	cases := []struct {
		path string
		call func(*medscale.Client) (*medscale.JSONObject, error)
	}{
		{"preflight", func(c *medscale.Client) (*medscale.JSONObject, error) {
			return c.WorkflowPreflight(context.Background(), ref)
		}},
		{"preview", func(c *medscale.Client) (*medscale.JSONObject, error) {
			return c.WorkflowPreview(context.Background(), ref)
		}},
		{"status", func(c *medscale.Client) (*medscale.JSONObject, error) {
			return c.WorkflowStatus(context.Background(), ref)
		}},
		{"review-receipts", func(c *medscale.Client) (*medscale.JSONObject, error) {
			return c.WorkflowSubmitReceipt(context.Background(), review)
		}},
		{"cancel", func(c *medscale.Client) (*medscale.JSONObject, error) {
			return c.WorkflowCancel(context.Background(), mutation)
		}},
	}
	for _, tc := range cases {
		t.Run(tc.path, func(t *testing.T) {
			for _, refused := range []bool{false, true} {
				calls := 0
				transport := roundTripFunc(func(req *http.Request) (*http.Response, error) {
					calls++
					if req.Method != http.MethodPost || req.URL.Path != "/v1/workflows/"+tc.path || req.URL.RawQuery != "" {
						t.Fatal("unexpected workflow transport target")
					}
					var body map[string]any
					decodeBody(t, req, &body)
					if body["run_id"] != ref.RunID || body["action_digest"] != ref.ActionDigest || body["request_id"] != key {
						t.Fatal("workflow reference changed in transport")
					}
					status := http.StatusOK
					response := `{"schema_version":"medscale.service.workflow_response.v1","committed_effect_count":0}`
					if refused {
						status = http.StatusServiceUnavailable
						response = `{"error":{"code":"workflow_mutation_unknown","message":"Governed workflow request refused.","details":[]}}`
					}
					return &http.Response{StatusCode: status, Header: http.Header{"Content-Type": {"application/json"}}, Body: io.NopCloser(strings.NewReader(response))}, nil
				})
				client, err := medscale.New("https://medscale.invalid", medscale.WithHTTPClient(&http.Client{Transport: transport}))
				if err != nil {
					t.Fatal(err)
				}
				result, err := tc.call(client)
				if calls != 1 {
					t.Fatal("workflow transport retried")
				}
				if refused {
					var apiError *medscale.APIError
					if !errors.As(err, &apiError) || apiError.Code() != "workflow_mutation_unknown" {
						t.Fatal("unknown mutation result was concealed")
					}
				} else if err != nil || (*result)["committed_effect_count"] != float64(0) {
					t.Fatal("workflow metadata changed")
				}
			}
		})
	}
}

type countingReadCloser struct {
	remaining int
	read      int
}

func (r *countingReadCloser) Read(p []byte) (int, error) {
	if r.remaining == 0 {
		return 0, io.EOF
	}
	n := len(p)
	if n > r.remaining {
		n = r.remaining
	}
	for i := 0; i < n; i++ {
		p[i] = 'x'
	}
	r.remaining -= n
	r.read += n
	return n, nil
}

func (r *countingReadCloser) Close() error { return nil }

func TestNewNormalizesBaseURL(t *testing.T) {
	client, err := medscale.New("https://example.com:8080///")
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	if got := client.BaseURL(); got != "https://example.com:8080" {
		t.Fatalf("BaseURL = %q, want trailing slashes trimmed", got)
	}
}

func TestNewRejectsInvalidBaseURL(t *testing.T) {
	if _, err := medscale.New("://not-a-url"); err == nil {
		t.Fatal("expected an error for an invalid base URL")
	}
}

func TestNewRejectsNonHTTPBaseURLs(t *testing.T) {
	for _, baseURL := range []string{
		"localhost:8080",
		"/relative",
		"ftp://example.com",
		"http:///missing-host",
		"http://:8080",
		"http://user:secret@example.com",
		"http://example.com/api/../v1",
		"http://example.com/api/%2e%2e/v1",
		"http://example.com?token=secret",
		"http://example.com#fragment",
	} {
		t.Run(baseURL, func(t *testing.T) {
			if _, err := medscale.New(baseURL); err == nil {
				t.Fatalf("New(%q) succeeded, want an error", baseURL)
			}
		})
	}
}

func TestNewRequiresHTTPSForNonLoopbackHosts(t *testing.T) {
	for _, baseURL := range []string{
		"http://example.com:8080",
		"http://medscale.internal:8080",
		"http://0.0.0.0:8080",
		"http://[::]:8080",
	} {
		t.Run(baseURL, func(t *testing.T) {
			if _, err := medscale.New(baseURL); err == nil {
				t.Fatalf("New(%q) succeeded without an insecure-HTTP opt-in", baseURL)
			}
		})
	}

	for _, baseURL := range []string{
		"http://localhost:8080",
		"http://LOCALHOST.:8080",
		"http://127.0.0.1:8080",
		"http://127.42.0.1:8080",
		"http://[::1]:8080",
	} {
		t.Run(baseURL, func(t *testing.T) {
			if _, err := medscale.New(baseURL); err != nil {
				t.Fatalf("New(%q): %v", baseURL, err)
			}
		})
	}

	client, err := medscale.New(
		"http://medscale.internal:8080",
		medscale.WithInsecureHTTP(),
	)
	if err != nil {
		t.Fatalf("New with explicit insecure HTTP: %v", err)
	}
	if got := client.BaseURL(); got != "http://medscale.internal:8080" {
		t.Fatalf("BaseURL = %q", got)
	}
}

func TestNewValidationErrorsDoNotExposeBaseURLSecrets(t *testing.T) {
	tests := []struct {
		baseURL string
		secret  string
	}{
		{"http://user:synthetic-password@example.com", "synthetic-password"},
		{"http://example.com?token=synthetic-query-token", "synthetic-query-token"},
		{"://synthetic-malformed-secret", "synthetic-malformed-secret"},
		{"http://example.com/synthetic-path-secret", "synthetic-path-secret"},
	}
	for _, test := range tests {
		_, err := medscale.New(test.baseURL)
		if err == nil {
			t.Fatalf("New(%q) unexpectedly succeeded", test.baseURL)
		}
		if strings.Contains(err.Error(), test.secret) {
			t.Fatalf("validation error exposed secret %q: %v", test.secret, err)
		}
	}
}

func TestNewPreservesBasePath(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/medscale/health" {
			t.Fatalf("path = %q, want /medscale/health", r.URL.Path)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{"status":"ok","service":"medscale"}`)
	})

	client, err := medscale.New(client.BaseURL() + "/medscale/")
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	if _, err := client.Health(context.Background()); err != nil {
		t.Fatalf("Health: %v", err)
	}
}

func TestDefaultClientDoesNotForwardClinicalTextAcrossRedirects(t *testing.T) {
	redirectTargetCalled := false
	target := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		redirectTargetCalled = true
		w.WriteHeader(http.StatusOK)
	}))
	defer target.Close()

	redirector := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		http.Redirect(w, r, target.URL+r.URL.Path, http.StatusTemporaryRedirect)
	}))
	defer redirector.Close()
	client, err := medscale.New(redirector.URL)
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	_, err = client.Deidentify(context.Background(), medscale.PIIDeidentifyRequest{
		Text: "synthetic patient Maria Garcia, MRN 12345",
	})
	apiErr, ok := medscale.AsAPIError(err)
	if !ok || apiErr.StatusCode != http.StatusTemporaryRedirect {
		t.Fatalf("Deidentify error = %v, want a 307 APIError", err)
	}
	if redirectTargetCalled {
		t.Fatal("default client forwarded clinical text to a redirect target")
	}
}

func TestCustomClientWithoutPolicyDoesNotForwardClinicalTextAcrossRedirects(t *testing.T) {
	redirectTargetCalled := false
	target := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		redirectTargetCalled = true
		w.WriteHeader(http.StatusOK)
	}))
	defer target.Close()

	redirector := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		http.Redirect(w, r, target.URL+r.URL.Path, http.StatusTemporaryRedirect)
	}))
	defer redirector.Close()

	httpClient := &http.Client{Timeout: time.Second}
	client, err := medscale.New(
		redirector.URL,
		medscale.WithHTTPClient(httpClient),
	)
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	_, err = client.Deidentify(context.Background(), medscale.PIIDeidentifyRequest{
		Text: "synthetic patient Maria Garcia, MRN 12345",
	})
	apiErr, ok := medscale.AsAPIError(err)
	if !ok || apiErr.StatusCode != http.StatusTemporaryRedirect {
		t.Fatalf("Deidentify error = %v, want a 307 APIError", err)
	}
	if redirectTargetCalled {
		t.Fatal("custom client with a nil policy forwarded clinical text")
	}
	if httpClient.CheckRedirect != nil {
		t.Fatal("WithHTTPClient mutated the caller's client")
	}
}

func TestCustomClientPreservesExplicitRedirectPolicy(t *testing.T) {
	policyCalled := false
	redirector := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		http.Redirect(w, r, "/elsewhere", http.StatusTemporaryRedirect)
	}))
	defer redirector.Close()

	httpClient := &http.Client{
		CheckRedirect: func(_ *http.Request, _ []*http.Request) error {
			policyCalled = true
			return http.ErrUseLastResponse
		},
	}
	client, err := medscale.New(redirector.URL, medscale.WithHTTPClient(httpClient))
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	_, err = client.Health(context.Background())
	apiErr, ok := medscale.AsAPIError(err)
	if !ok || apiErr.StatusCode != http.StatusTemporaryRedirect {
		t.Fatalf("Health error = %v, want a 307 APIError", err)
	}
	if !policyCalled {
		t.Fatal("explicit redirect policy was not used")
	}
}

func TestWithHTTPClient(t *testing.T) {
	called := false
	httpClient := &http.Client{Transport: roundTripFunc(func(req *http.Request) (*http.Response, error) {
		called = true
		return &http.Response{
			StatusCode: http.StatusOK,
			Header:     make(http.Header),
			Body:       io.NopCloser(strings.NewReader(`{"status":"ok","service":"medscale"}`)),
			Request:    req,
		}, nil
	})}
	client, err := medscale.New("https://medscale.invalid", medscale.WithHTTPClient(httpClient))
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	if _, err := client.Health(context.Background()); err != nil {
		t.Fatalf("Health: %v", err)
	}
	if !called {
		t.Fatal("custom HTTP client was not used")
	}
}

func TestTransportErrorsDoNotExposeBasePathsOrJobIDs(t *testing.T) {
	httpClient := &http.Client{Transport: roundTripFunc(func(req *http.Request) (*http.Response, error) {
		return nil, errors.New("synthetic dial failure")
	})}
	client, err := medscale.New(
		"https://medscale.invalid/synthetic-base-secret",
		medscale.WithHTTPClient(httpClient),
	)
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	_, err = client.GetJob(context.Background(), "synthetic-patient-job-id")
	if err == nil {
		t.Fatal("GetJob unexpectedly succeeded")
	}
	for _, secret := range []string{"synthetic-base-secret", "synthetic-patient-job-id"} {
		if strings.Contains(err.Error(), secret) {
			t.Fatalf("transport error exposed %q: %v", secret, err)
		}
	}
}

func TestEndpointMethodsAndPaths(t *testing.T) {
	tests := []struct {
		name   string
		method string
		path   string
		call   func(*medscale.Client) error
	}{
		{"Analyze", http.MethodPost, "/analyze", func(c *medscale.Client) error {
			_, err := c.Analyze(context.Background(), medscale.AnalyzeRequest{Text: "note"})
			return err
		}},
		{"ExtractPII", http.MethodPost, "/pii/extract", func(c *medscale.Client) error {
			_, err := c.ExtractPII(context.Background(), medscale.PIIExtractRequest{Text: "note"})
			return err
		}},
		{"ExtractPIIStream", http.MethodPost, "/pii/extract/stream", func(c *medscale.Client) error {
			stream, err := c.ExtractPIIStream(context.Background(), medscale.PIIExtractStreamRequest{Text: "note"})
			if err != nil {
				return err
			}
			return stream.Close()
		}},
		{"Deidentify", http.MethodPost, "/pii/deidentify", func(c *medscale.Client) error {
			_, err := c.Deidentify(context.Background(), medscale.PIIDeidentifyRequest{Text: "note"})
			return err
		}},
		{"DeidentifyStream", http.MethodPost, "/pii/deidentify/stream", func(c *medscale.Client) error {
			stream, err := c.DeidentifyStream(context.Background(), medscale.PIIDeidentifyStreamRequest{Text: "note"})
			if err != nil {
				return err
			}
			return stream.Close()
		}},
		{"PrivacyGateway", http.MethodPost, "/privacy-gateway/complete", func(c *medscale.Client) error {
			_, err := c.PrivacyGateway(context.Background(), medscale.PrivacyGatewayRequest{Text: "note"})
			return err
		}},
		{"Health", http.MethodGet, "/health", func(c *medscale.Client) error {
			_, err := c.Health(context.Background())
			return err
		}},
		{"Livez", http.MethodGet, "/livez", func(c *medscale.Client) error {
			_, err := c.Livez(context.Background())
			return err
		}},
		{"Readyz", http.MethodGet, "/readyz", func(c *medscale.Client) error {
			_, err := c.Readyz(context.Background())
			return err
		}},
		{"LoadedModels", http.MethodGet, "/models/loaded", func(c *medscale.Client) error {
			_, err := c.LoadedModels(context.Background())
			return err
		}},
		{"UnloadModels", http.MethodPost, "/models/unload", func(c *medscale.Client) error {
			_, err := c.UnloadModels(context.Background(), medscale.ModelUnloadRequest{All: true})
			return err
		}},
		{"CreateJob", http.MethodPost, "/jobs", func(c *medscale.Client) error {
			_, err := c.CreateJob(context.Background(), medscale.DeidentifyJobRequest{
				Documents: []medscale.DeidentifyJobDocument{{Text: "note"}},
			})
			return err
		}},
		{"GetJob", http.MethodGet, "/jobs/job%2F1", func(c *medscale.Client) error {
			_, err := c.GetJob(context.Background(), "job/1")
			return err
		}},
		{"StartSMARTBackendIngestion", http.MethodPost, "/fhir/smart-backend/ingestions", func(c *medscale.Client) error {
			_, err := c.StartSMARTBackendIngestion(context.Background(), medscale.SMARTBackendIngestionRequest{})
			return err
		}},
		{"SMARTBackendIngestionStatus", http.MethodGet, "/fhir/smart-backend/ingestions/job%2F1", func(c *medscale.Client) error {
			_, err := c.SMARTBackendIngestionStatus(context.Background(), "job/1")
			return err
		}},
		{"SMARTBackendIngestionSummary", http.MethodGet, "/fhir/smart-backend/ingestions/job%2F1/summary", func(c *medscale.Client) error {
			_, err := c.SMARTBackendIngestionSummary(context.Background(), "job/1")
			return err
		}},
	}

	for _, test := range tests {
		t.Run(test.name, func(t *testing.T) {
			client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
				if r.Method != test.method || r.URL.EscapedPath() != test.path {
					t.Fatalf("request = %s %s, want %s %s", r.Method, r.URL.EscapedPath(), test.method, test.path)
				}
				contentType := "application/json"
				if test.path == "/pii/extract/stream" || test.path == "/pii/deidentify/stream" {
					contentType = "application/x-ndjson"
				}
				w.Header().Set("Content-Type", contentType)
				_, _ = io.WriteString(w, "{}")
			})
			if err := test.call(client); err != nil {
				t.Fatalf("call failed: %v", err)
			}
		})
	}
}

func TestStartSMARTBackendIngestionSendsIdempotencyKey(t *testing.T) {
	const key = "synthetic-retry-key-0001"
	var received []string
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost || r.URL.Path != "/fhir/smart-backend/ingestions" {
			t.Fatalf("request = %s %s", r.Method, r.URL.Path)
		}
		received = append(received, r.Header.Values("Idempotency-Key")...)
		if got := r.Header.Get("Content-Type"); got != "application/json" {
			t.Fatalf("Content-Type = %q", got)
		}
		w.Header().Set("Content-Type", "application/json")
		w.Header().Set("Idempotency-Replayed", "true")
		_, _ = io.WriteString(w, `{"job_id":"job-1","status":"running"}`)
	})

	status, err := client.StartSMARTBackendIngestionWithIdempotencyKey(
		context.Background(),
		medscale.SMARTBackendIngestionRequest{OutputDir: "synthetic-out"},
		key,
	)
	if err != nil {
		t.Fatalf("StartSMARTBackendIngestionWithIdempotencyKey: %v", err)
	}
	if status.JobID != "job-1" {
		t.Fatalf("job ID = %q", status.JobID)
	}
	if _, err := client.StartSMARTBackendIngestion(
		context.Background(),
		medscale.SMARTBackendIngestionRequest{OutputDir: "synthetic-out"},
	); err != nil {
		t.Fatalf("StartSMARTBackendIngestion: %v", err)
	}
	if len(received) != 1 || received[0] != key {
		t.Fatalf("Idempotency-Key values = %q, want one %q", received, key)
	}

	if _, err := client.StartSMARTBackendIngestionWithIdempotencyKey(
		context.Background(),
		medscale.SMARTBackendIngestionRequest{},
		"  ",
	); err == nil {
		t.Fatal("blank idempotency key was accepted")
	}
}

func TestAnalyze(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost || r.URL.Path != "/analyze" {
			t.Fatalf("unexpected request: %s %s", r.Method, r.URL.Path)
		}
		if ct := r.Header.Get("Content-Type"); ct != "application/json" {
			t.Fatalf("Content-Type = %q, want application/json", ct)
		}
		var req medscale.AnalyzeRequest
		decodeBody(t, r, &req)
		if req.Text != "Patient started imatinib." {
			t.Fatalf("Text = %q", req.Text)
		}
		if req.AggregationStrategy == nil || *req.AggregationStrategy != medscale.AggregationSimple {
			t.Fatalf("AggregationStrategy = %v, want simple", req.AggregationStrategy)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{
			"text": "Patient started imatinib.",
			"entities": [{"text": "imatinib", "label": "CHEM", "confidence": 0.98, "start": 16, "end": 24, "metadata": {}}],
			"model_name": "disease_detection_superclinical",
			"timestamp": "2026-01-01T00:00:00Z",
			"processing_time": 0.01,
			"metadata": {}
		}`)
	})

	strategy := medscale.AggregationSimple
	resp, err := client.Analyze(context.Background(), medscale.AnalyzeRequest{
		Text:                "Patient started imatinib.",
		ModelName:           "disease_detection_superclinical",
		ConfidenceThreshold: ptrFloat(0.25),
		AggregationStrategy: &strategy,
		KeepAlive:           "5m",
	})
	if err != nil {
		t.Fatalf("Analyze: %v", err)
	}
	if len(resp.Entities) != 1 || resp.Entities[0].Label != "CHEM" {
		t.Fatalf("unexpected entities: %+v", resp.Entities)
	}
	if resp.Entities[0].Start == nil || *resp.Entities[0].Start != 16 {
		t.Fatalf("Start = %v, want 16", resp.Entities[0].Start)
	}
}

func TestExtractPII(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/pii/extract" {
			t.Fatalf("path = %q", r.URL.Path)
		}
		var req medscale.PIIExtractRequest
		decodeBody(t, r, &req)
		if req.Lang != medscale.LangES {
			t.Fatalf("Lang = %q, want es", req.Lang)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{
			"text": "Maria Garcia",
			"entities": [{"text": "Maria Garcia", "label": "PATIENT", "confidence": 0.99, "start": 0, "end": 12, "metadata": {}}],
			"model_name": "pii",
			"timestamp": "2026-01-01T00:00:00Z",
			"processing_time": null,
			"metadata": {}
		}`)
	})

	resp, err := client.ExtractPII(context.Background(), medscale.PIIExtractRequest{
		Text: "Maria Garcia",
		Lang: medscale.LangES,
	})
	if err != nil {
		t.Fatalf("ExtractPII: %v", err)
	}
	if resp.ProcessingTime != nil {
		t.Fatalf("ProcessingTime = %v, want nil", resp.ProcessingTime)
	}
	if len(resp.Entities) != 1 || resp.Entities[0].Label != "PATIENT" {
		t.Fatalf("unexpected entities: %+v", resp.Entities)
	}
}

func TestExtractPIIStream(t *testing.T) {
	const ndjson = "{\"type\":\"emit\",\"entity_id\":\"ent-1\",\"span\":{\"id\":\"ent-1\",\"label\":\"NAME\",\"start\":0,\"end\":5,\"byte_start\":0,\"byte_end\":5,\"score\":0.99,\"text\":\"Maria\"},\"audit\":{\"type\":\"emit\"}}\n{\"type\":\"final\",\"audit\":{\"type\":\"final\"}}\n"
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/pii/extract/stream" {
			t.Fatalf("path = %q", r.URL.Path)
		}
		if accept := r.Header.Get("Accept"); accept != "application/x-ndjson" {
			t.Fatalf("Accept = %q, want application/x-ndjson", accept)
		}
		w.Header().Set("Content-Type", "application/x-ndjson")
		_, _ = io.WriteString(w, ndjson)
	})

	stream, err := client.ExtractPIIStream(context.Background(), medscale.PIIExtractStreamRequest{
		Text:      "hello",
		ChunkSize: 512,
	})
	if err != nil {
		t.Fatalf("ExtractPIIStream: %v", err)
	}
	defer stream.Close()

	if !stream.Next() {
		t.Fatalf("first Next = false: %v", stream.Err())
	}
	event := stream.Event()
	if event.Type != "emit" || event.Span == nil || event.Span.Label != "NAME" {
		t.Fatalf("unexpected first event: %+v", event)
	}
	if event.Span.Text == nil || *event.Span.Text != "Maria" {
		t.Fatalf("span text = %v, want Maria", event.Span.Text)
	}
	if !stream.Next() || stream.Event().Type != "final" {
		t.Fatalf("unexpected final event: %+v, err=%v", stream.Event(), stream.Err())
	}
	if stream.Next() {
		t.Fatal("unexpected third stream event")
	}
	if err := stream.Err(); err != nil {
		t.Fatalf("stream error: %v", err)
	}
}

func TestExtractPIIStreamReturnsBeforeResponseCompletes(t *testing.T) {
	release := make(chan struct{})
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/x-ndjson")
		_, _ = io.WriteString(w, "{\"type\":\"emit\",\"audit\":{\"type\":\"emit\"}}\n")
		flusher, ok := w.(http.Flusher)
		if !ok {
			t.Error("test response writer does not support flushing")
			return
		}
		flusher.Flush()
		<-release
		_, _ = io.WriteString(w, "{\"type\":\"final\",\"audit\":{\"type\":\"final\"}}\n")
	}))
	defer func() {
		select {
		case <-release:
		default:
			close(release)
		}
		srv.Close()
	}()

	client, err := medscale.New(srv.URL)
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	type result struct {
		stream *medscale.PIIExtractStream
		err    error
	}
	resultCh := make(chan result, 1)
	go func() {
		stream, streamErr := client.ExtractPIIStream(
			context.Background(),
			medscale.PIIExtractStreamRequest{Text: "synthetic note"},
		)
		resultCh <- result{stream: stream, err: streamErr}
	}()

	var got result
	select {
	case got = <-resultCh:
	case <-time.After(time.Second):
		t.Fatal("ExtractPIIStream waited for the response to finish")
	}
	if got.err != nil {
		t.Fatalf("ExtractPIIStream: %v", got.err)
	}
	defer got.stream.Close()
	if !got.stream.Next() || got.stream.Event().Type != "emit" {
		t.Fatalf("first event = %+v, err=%v", got.stream.Event(), got.stream.Err())
	}
	close(release)
}

func TestExtractPIIStreamBoundsEachEvent(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/x-ndjson")
		_, _ = io.WriteString(w, "{\"type\":\"emit\",\"audit\":{\"padding\":\"")
		_, _ = io.WriteString(w, strings.Repeat("x", 1024))
		_, _ = io.WriteString(w, "\"}}\n")
	}))
	defer srv.Close()
	client, err := medscale.New(srv.URL, medscale.WithMaxStreamEventBytes(128))
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	stream, err := client.ExtractPIIStream(
		context.Background(),
		medscale.PIIExtractStreamRequest{Text: "synthetic note"},
	)
	if err != nil {
		t.Fatalf("ExtractPIIStream: %v", err)
	}
	defer stream.Close()
	if stream.Next() {
		t.Fatal("oversized event unexpectedly decoded")
	}
	if stream.Err() == nil {
		t.Fatal("oversized event should produce a stream error")
	}
}

func TestExtractPIIStreamRejectsNonNDJSONSuccess(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{"error":{"code":"proxy_error"}}`)
	})

	stream, err := client.ExtractPIIStream(
		context.Background(),
		medscale.PIIExtractStreamRequest{Text: "synthetic note"},
	)
	if err == nil || !strings.Contains(err.Error(), "non-NDJSON") {
		t.Fatalf("ExtractPIIStream error = %v, want a non-NDJSON error", err)
	}
	if stream != nil {
		t.Fatal("non-NDJSON response returned a stream")
	}
}

func TestExtractPIIStreamRejectsNonObjectEvent(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/x-ndjson; charset=utf-8")
		_, _ = io.WriteString(w, "null\n")
	})

	stream, err := client.ExtractPIIStream(
		context.Background(),
		medscale.PIIExtractStreamRequest{Text: "synthetic note"},
	)
	if err != nil {
		t.Fatalf("ExtractPIIStream: %v", err)
	}
	defer stream.Close()
	if stream.Next() {
		t.Fatal("null event unexpectedly decoded")
	}
	if err := stream.Err(); err == nil || !strings.Contains(err.Error(), "not a JSON object") {
		t.Fatalf("stream error = %v, want a JSON-object error", err)
	}
}

func TestExtractPIIStreamRejectsObjectWithoutEventType(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/x-ndjson")
		_, _ = io.WriteString(w, `{"error":{"message":"synthetic upstream body"}}`+"\n")
	})

	stream, err := client.ExtractPIIStream(
		context.Background(),
		medscale.PIIExtractStreamRequest{Text: "synthetic note"},
	)
	if err != nil {
		t.Fatalf("ExtractPIIStream: %v", err)
	}
	defer stream.Close()
	if stream.Next() {
		t.Fatal("object without an event type unexpectedly decoded")
	}
	if err := stream.Err(); err == nil || !strings.Contains(err.Error(), "has no type") {
		t.Fatalf("stream error = %v, want a missing-type error", err)
	}
}

func TestDeidentify(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/pii/deidentify" {
			t.Fatalf("path = %q", r.URL.Path)
		}
		var req medscale.PIIDeidentifyRequest
		decodeBody(t, r, &req)
		if req.Method != medscale.MethodMask {
			t.Fatalf("Method = %q, want mask", req.Method)
		}
		if !req.KeepMapping {
			t.Fatalf("KeepMapping = false, want true")
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{
			"original_text": "Maria Garcia",
			"deidentified_text": "[PATIENT]",
			"pii_entities": [],
			"method": "mask",
			"timestamp": "2026-01-01T00:00:00Z",
			"num_entities_redacted": 1,
			"metadata": {},
			"audit_report": null,
			"mapping": {"[PATIENT]": "Maria Garcia"}
		}`)
	})

	resp, err := client.Deidentify(context.Background(), medscale.PIIDeidentifyRequest{
		Text:        "Maria Garcia",
		Method:      medscale.MethodMask,
		Lang:        medscale.LangES,
		KeepMapping: true,
	})
	if err != nil {
		t.Fatalf("Deidentify: %v", err)
	}
	if resp.DeidentifiedText != "[PATIENT]" {
		t.Fatalf("DeidentifiedText = %q", resp.DeidentifiedText)
	}
	if resp.NumEntitiesRedacted != 1 {
		t.Fatalf("NumEntitiesRedacted = %d, want 1", resp.NumEntitiesRedacted)
	}
	if resp.Mapping["[PATIENT]"] != "Maria Garcia" {
		t.Fatalf("mapping missing entry: %+v", resp.Mapping)
	}
}

func TestDeidentifyStream(t *testing.T) {
	const ndjson = "{\"type\":\"chunk\",\"index\":0,\"redacted_text\":\"Patient [NAME]\"}\n{\"type\":\"final\",\"audit\":{\"span_count\":1},\"spans\":[],\"mapping\":{\"[NAME]\":\"Maria Garcia\"}}\n"
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/pii/deidentify/stream" {
			t.Fatalf("path = %q", r.URL.Path)
		}
		if accept := r.Header.Get("Accept"); accept != "application/x-ndjson" {
			t.Fatalf("Accept = %q, want application/x-ndjson", accept)
		}
		var req medscale.PIIDeidentifyStreamRequest
		decodeBody(t, r, &req)
		if req.ChunkSize != 512 {
			t.Fatalf("ChunkSize = %d, want 512", req.ChunkSize)
		}
		w.Header().Set("Content-Type", "application/x-ndjson")
		_, _ = io.WriteString(w, ndjson)
	})

	stream, err := client.DeidentifyStream(
		context.Background(),
		medscale.PIIDeidentifyStreamRequest{
			Text:        "Patient Maria Garcia",
			Method:      medscale.MethodMask,
			KeepMapping: true,
			ChunkSize:   512,
		},
	)
	if err != nil {
		t.Fatalf("DeidentifyStream: %v", err)
	}
	defer stream.Close()

	if !stream.Next() {
		t.Fatalf("first Next = false: %v", stream.Err())
	}
	if event := stream.Event(); event.Type != "chunk" || event.RedactedText != "Patient [NAME]" {
		t.Fatalf("unexpected chunk event: %+v", event)
	}
	if !stream.Next() {
		t.Fatalf("final Next = false: %v", stream.Err())
	}
	final := stream.Event()
	if final.Type != "final" || final.Mapping["[NAME]"] != "Maria Garcia" {
		t.Fatalf("unexpected final event: %+v", final)
	}
	if stream.Next() {
		t.Fatal("unexpected third stream event")
	}
	if err := stream.Err(); err != nil {
		t.Fatalf("stream error: %v", err)
	}
}

func TestHealth(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodGet || r.URL.Path != "/health" {
			t.Fatalf("unexpected request: %s %s", r.Method, r.URL.Path)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{"status":"ok","service":"medscale","version":"1.0.0","profile":"default"}`)
	})

	resp, err := client.Health(context.Background())
	if err != nil {
		t.Fatalf("Health: %v", err)
	}
	if resp.Status != "ok" || resp.Service != "medscale" {
		t.Fatalf("unexpected health: %+v", resp)
	}
}

func TestLoadedModels(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.Path != "/models/loaded" {
			t.Fatalf("path = %q", r.URL.Path)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{
			"default_keep_alive_seconds": 300,
			"max_resident_models": 2,
			"warm_models": ["pii"],
			"models": {"pii": {"pipelines": 1, "resident": true}},
			"resident_memory_bytes": 1024
		}`)
	})

	resp, err := client.LoadedModels(context.Background())
	if err != nil {
		t.Fatalf("LoadedModels: %v", err)
	}
	if resp.MaxResidentModels == nil || *resp.MaxResidentModels != 2 {
		t.Fatalf("MaxResidentModels = %v, want 2", resp.MaxResidentModels)
	}
	if _, ok := resp.Models["pii"]; !ok {
		t.Fatalf("expected pii in models: %+v", resp.Models)
	}
	if resp.Raw["resident_memory_bytes"] == nil {
		t.Fatalf("Raw should retain open-ended fields: %+v", resp.Raw)
	}
}

func TestUnloadModels(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost || r.URL.Path != "/models/unload" {
			t.Fatalf("unexpected request: %s %s", r.Method, r.URL.Path)
		}
		var req medscale.ModelUnloadRequest
		decodeBody(t, r, &req)
		if req.ModelName != "pii" {
			t.Fatalf("ModelName = %q, want pii", req.ModelName)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{"unloaded": true, "model_name": "pii", "released": {"pipelines": 1}}`)
	})

	resp, err := client.UnloadModels(context.Background(), medscale.ModelUnloadRequest{ModelName: "pii"})
	if err != nil {
		t.Fatalf("UnloadModels: %v", err)
	}
	if resp.Unloaded == nil || !*resp.Unloaded {
		t.Fatalf("Unloaded = %v, want true", resp.Unloaded)
	}
	if resp.Released["pipelines"] != 1 {
		t.Fatalf("Released = %+v", resp.Released)
	}
}

func TestAPIErrorEnvelope(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusUnprocessableEntity)
		_, _ = io.WriteString(w, `{"error":{"code":"validation_error","message":"Text must not be blank","details":[{"field":"text","message":"blank"}],"request_id":"req-1"}}`)
	})

	_, err := client.Deidentify(context.Background(), medscale.PIIDeidentifyRequest{Text: "   "})
	if err == nil {
		t.Fatal("expected an error")
	}
	apiErr, ok := medscale.AsAPIError(err)
	if !ok {
		t.Fatalf("expected *APIError, got %T", err)
	}
	if apiErr.StatusCode != http.StatusUnprocessableEntity {
		t.Fatalf("StatusCode = %d, want 422", apiErr.StatusCode)
	}
	if apiErr.Code() != "validation_error" {
		t.Fatalf("Code = %q, want validation_error", apiErr.Code())
	}
	if apiErr.Envelope.Error.Message != "Text must not be blank" {
		t.Fatalf("Message = %q", apiErr.Envelope.Error.Message)
	}
	if apiErr.Details() == nil {
		t.Fatal("Details should be populated")
	}
	if apiErr.Envelope.Error.RequestID != "req-1" {
		t.Fatalf("RequestID = %q, want req-1", apiErr.Envelope.Error.RequestID)
	}
	if got := apiErr.Error(); !strings.Contains(got, "422") ||
		strings.Contains(got, "validation_error") ||
		strings.Contains(got, "Text must not be blank") {
		t.Fatalf("Error() = %q, want a PHI-safe status-only summary", got)
	}
}

func TestAPIErrorDefaultStringOmitsEnvelopeMessageAndDetails(t *testing.T) {
	const sensitive = "synthetic patient Maria Garcia, MRN 12345"
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusUnprocessableEntity)
		_, _ = io.WriteString(w, `{"error":{"code":"validation_error","message":"`+sensitive+`","details":"`+sensitive+`"}}`)
	})

	_, err := client.Deidentify(context.Background(), medscale.PIIDeidentifyRequest{
		Text: "synthetic note",
	})
	apiErr, ok := medscale.AsAPIError(err)
	if !ok {
		t.Fatalf("expected *APIError, got %T", err)
	}
	if apiErr.Envelope.Error.Message != sensitive || apiErr.Details() != sensitive {
		t.Fatal("typed APIError did not preserve the explicit service envelope")
	}
	if strings.Contains(apiErr.Error(), sensitive) {
		t.Fatal("default APIError string exposed service message or details")
	}
}

func TestAPIErrorNonEnvelopeFallback(t *testing.T) {
	const sensitiveBody = "upstream rendered patient: Maria Garcia, MRN 12345"
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.WriteHeader(http.StatusBadGateway)
		_, _ = io.WriteString(w, sensitiveBody)
	})

	_, err := client.Health(context.Background())
	apiErr, ok := medscale.AsAPIError(err)
	if !ok {
		t.Fatalf("expected *APIError, got %T", err)
	}
	if apiErr.StatusCode != http.StatusBadGateway {
		t.Fatalf("StatusCode = %d, want 502", apiErr.StatusCode)
	}
	if apiErr.Code() != "http_error" {
		t.Fatalf("Code = %q, want http_error", apiErr.Code())
	}
	if apiErr.Details() != nil {
		t.Fatalf("Details = %#v, want fail-closed nil", apiErr.Details())
	}
	encoded, marshalErr := json.Marshal(apiErr.Envelope)
	if marshalErr != nil {
		t.Fatalf("marshal fallback envelope: %v", marshalErr)
	}
	if strings.Contains(apiErr.Error(), sensitiveBody) || strings.Contains(string(encoded), sensitiveBody) {
		t.Fatal("malformed upstream body was retained in APIError")
	}
}

func TestAPIErrorRejectsUntrustedOrMalformedEnvelopes(t *testing.T) {
	const sensitive = "Maria Garcia, MRN 12345"
	tests := []struct {
		name        string
		contentType string
		body        string
	}{
		{
			name:        "wrong content type",
			contentType: "text/plain",
			body:        `{"error":{"code":"proxy_error","message":"` + sensitive + `","details":"` + sensitive + `"}}`,
		},
		{
			name:        "missing message",
			contentType: "application/json",
			body:        `{"error":{"code":"proxy_error","details":"` + sensitive + `"}}`,
		},
	}
	for _, test := range tests {
		t.Run(test.name, func(t *testing.T) {
			client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
				w.Header().Set("Content-Type", test.contentType)
				w.WriteHeader(http.StatusBadGateway)
				_, _ = io.WriteString(w, test.body)
			})
			_, err := client.Health(context.Background())
			apiErr, ok := medscale.AsAPIError(err)
			if !ok {
				t.Fatalf("expected *APIError, got %T", err)
			}
			encoded, marshalErr := json.Marshal(apiErr.Envelope)
			if marshalErr != nil {
				t.Fatalf("marshal fallback envelope: %v", marshalErr)
			}
			if apiErr.Details() != nil || strings.Contains(string(encoded), sensitive) {
				t.Fatalf("untrusted error body was retained: %s", encoded)
			}
		})
	}
}

func TestAPIErrorFallbackReadsMalformedBodyWithBound(t *testing.T) {
	body := &countingReadCloser{remaining: 4 << 20}
	httpClient := &http.Client{Transport: roundTripFunc(func(req *http.Request) (*http.Response, error) {
		return &http.Response{
			StatusCode: http.StatusBadGateway,
			Header:     make(http.Header),
			Body:       body,
			Request:    req,
		}, nil
	})}
	client, err := medscale.New("https://medscale.invalid", medscale.WithHTTPClient(httpClient))
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	_, err = client.Health(context.Background())
	apiErr, ok := medscale.AsAPIError(err)
	if !ok {
		t.Fatalf("expected *APIError, got %T", err)
	}
	if apiErr.Details() != nil {
		t.Fatalf("Details = %#v, want fail-closed nil", apiErr.Details())
	}
	if body.read >= 4<<20 {
		t.Fatalf("client read an unbounded error body: %d bytes", body.read)
	}
}

func TestBufferedResponseBodyIsBounded(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, strings.Repeat("x", 1024))
	})
	limited, err := medscale.New(client.BaseURL(), medscale.WithMaxResponseBodyBytes(128))
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	if _, err := limited.Health(context.Background()); !errors.Is(err, medscale.ErrResponseTooLarge) {
		t.Fatalf("Health error = %v, want ErrResponseTooLarge", err)
	}
}

func TestMaximumResponseLimitDoesNotOverflow(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{"status":"ok","service":"medscale"}`)
	})
	unbounded, err := medscale.New(
		client.BaseURL(),
		medscale.WithMaxResponseBodyBytes(math.MaxInt64),
	)
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	response, err := unbounded.Health(context.Background())
	if err != nil {
		t.Fatalf("Health: %v", err)
	}
	if response.Status != "ok" {
		t.Fatalf("Health status = %q, want ok", response.Status)
	}
}

func TestTypedResponsesRequireJSONObject(t *testing.T) {
	for _, body := range []string{"", "null", "[]", `"ok"`} {
		t.Run(body, func(t *testing.T) {
			client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
				w.Header().Set("Content-Type", "application/json")
				_, _ = io.WriteString(w, body)
			})
			response, err := client.Health(context.Background())
			if err == nil || !strings.Contains(err.Error(), "not a JSON object") {
				t.Fatalf("Health error = %v, want a JSON-object error", err)
			}
			if response != nil {
				t.Fatalf("Health response = %+v, want nil", response)
			}
		})
	}
}

func TestContextCancellation(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{"status":"ok","service":"medscale","version":"1.0.0","profile":"default"}`)
	})

	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	if _, err := client.Health(ctx); err == nil {
		t.Fatal("expected a context cancellation error")
	}
}

func TestGetJobEscapesPath(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.URL.EscapedPath() != "/jobs/job%2F1" {
			t.Fatalf("escaped path = %q", r.URL.EscapedPath())
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{"id":"job/1","status":"done","progress_percent":100,"document_count":1,"processed_count":1,"failed_count":0,"label_histogram":{},"spans":[],"documents":[],"error":null,"webhook":null,"webhook_delivery":null,"created_at":"t","updated_at":"t","started_at":null,"completed_at":null,"expires_at":"t"}`)
	})

	resp, err := client.GetJob(context.Background(), "job/1")
	if err != nil {
		t.Fatalf("GetJob: %v", err)
	}
	if resp.Status != medscale.JobDone {
		t.Fatalf("Status = %q, want done", resp.Status)
	}
}

func TestGetJobDecodesKeyedAndOmittedDigests(t *testing.T) {
	digest := `{"alg":"hmac-sha256","key_id":"synthetic-key","value":"` + strings.Repeat("a", 64) + `"}`
	bodies := map[string]string{
		"keyed": `{"schema_version":3,"id":"keyed","status":"done",` +
			`"digests":{"mode":"keyed","alg":"hmac-sha256","key_id":"synthetic-key","reason":null},` +
			`"spans":[{"document_id":"d","start":0,"end":4,"label":"ID","text_digest":` + digest + `,"confidence":0.9}],` +
			`"documents":[{"id":"d","length":4,"text_digest":` + digest + `}],` +
			`"webhook":{"configured":true,"url_digest":` + digest + `,"max_attempts":1,"backoff_seconds":0}}`,
		"omitted": `{"schema_version":3,"id":"omitted","status":"done",` +
			`"digests":{"mode":"omitted","alg":null,"key_id":null,"reason":"digest_key_unconfigured"},` +
			`"spans":[{"document_id":"d","start":0,"end":4,"label":"ID","text_digest":null,"confidence":0.9}],` +
			`"documents":[{"id":"d","length":4,"text_digest":null}],` +
			`"webhook":{"configured":true,"url_digest":null,"max_attempts":1,"backoff_seconds":0}}`,
	}
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, bodies[strings.TrimPrefix(r.URL.Path, "/jobs/")])
	})

	keyed, err := client.GetJob(context.Background(), "keyed")
	if err != nil {
		t.Fatalf("GetJob keyed: %v", err)
	}
	if keyed.SchemaVersion != 3 || keyed.Digests == nil || keyed.Digests.Mode != "keyed" {
		t.Fatalf("keyed record markers = %d %+v", keyed.SchemaVersion, keyed.Digests)
	}
	for _, got := range []*medscale.KeyedDigest{
		keyed.Spans[0].TextDigest,
		keyed.Documents[0].TextDigest,
		keyed.Webhook.URLDigest,
	} {
		if got == nil || got.Alg != "hmac-sha256" || got.KeyID != "synthetic-key" || len(got.Value) != 64 {
			t.Fatalf("keyed digest = %+v", got)
		}
	}

	omitted, err := client.GetJob(context.Background(), "omitted")
	if err != nil {
		t.Fatalf("GetJob omitted: %v", err)
	}
	if omitted.Digests == nil || omitted.Digests.Mode != "omitted" || omitted.Digests.Reason == nil ||
		*omitted.Digests.Reason != "digest_key_unconfigured" || omitted.Digests.KeyID != nil {
		t.Fatalf("omitted record markers = %+v", omitted.Digests)
	}
	if omitted.Spans[0].TextDigest != nil || omitted.Documents[0].TextDigest != nil || omitted.Webhook.URLDigest != nil {
		t.Fatal("omitted record decoded a digest")
	}
}

func TestJobMethodsRejectAmbiguousPathSegments(t *testing.T) {
	called := false
	httpClient := &http.Client{Transport: roundTripFunc(func(req *http.Request) (*http.Response, error) {
		called = true
		return nil, errors.New("unexpected request")
	})}
	client, err := medscale.New("https://medscale.invalid", medscale.WithHTTPClient(httpClient))
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	calls := []struct {
		name string
		call func(string) error
	}{
		{"GetJob", func(id string) error { _, err := client.GetJob(context.Background(), id); return err }},
		{"SMARTBackendIngestionStatus", func(id string) error {
			_, err := client.SMARTBackendIngestionStatus(context.Background(), id)
			return err
		}},
		{"SMARTBackendIngestionSummary", func(id string) error {
			_, err := client.SMARTBackendIngestionSummary(context.Background(), id)
			return err
		}},
	}
	for _, call := range calls {
		for _, jobID := range []string{"", "   ", ".", ".."} {
			t.Run(call.name+"/"+jobID, func(t *testing.T) {
				if err := call.call(jobID); err == nil {
					t.Fatalf("job ID %q unexpectedly succeeded", jobID)
				}
			})
		}
	}
	if called {
		t.Fatal("invalid job ID reached the HTTP transport")
	}
}

func TestCreateJobSupportsFractionalWebhookBackoff(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost || r.URL.Path != "/jobs" {
			t.Fatalf("unexpected request: %s %s", r.Method, r.URL.Path)
		}
		var req medscale.DeidentifyJobRequest
		decodeBody(t, r, &req)
		if req.Webhook == nil || req.Webhook.BackoffSeconds == nil || *req.Webhook.BackoffSeconds != 0.25 {
			t.Fatalf("Webhook = %+v, want a 0.25-second backoff", req.Webhook)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{
			"id":"job-1",
			"status":"queued",
			"webhook":{
				"configured":true,
				"url_digest":null,
				"max_attempts":3,
				"backoff_seconds":0.25
			}
		}`)
	})

	resp, err := client.CreateJob(context.Background(), medscale.DeidentifyJobRequest{
		Documents: []medscale.DeidentifyJobDocument{{Text: "synthetic note"}},
		Webhook: &medscale.JobWebhookRequest{
			URL:            "https://example.com/callback",
			Secret:         "synthetic-secret",
			MaxAttempts:    3,
			BackoffSeconds: ptrFloat(0.25),
		},
	})
	if err != nil {
		t.Fatalf("CreateJob: %v", err)
	}
	if resp.Webhook == nil || resp.Webhook.BackoffSeconds != 0.25 {
		t.Fatalf("Webhook = %+v, want a 0.25-second backoff", resp.Webhook)
	}
}

func TestOptionalZeroValuesAreSent(t *testing.T) {
	client, _ := newServer(t, func(w http.ResponseWriter, r *http.Request) {
		switch r.URL.Path {
		case "/pii/extract/stream":
			var req medscale.PIIExtractStreamRequest
			decodeBody(t, r, &req)
			if req.TokenizerContextChars == nil || *req.TokenizerContextChars != 0 {
				t.Fatalf("TokenizerContextChars = %v, want explicit zero", req.TokenizerContextChars)
			}
			w.Header().Set("Content-Type", "application/x-ndjson")
			_, _ = io.WriteString(w, "{\"event\":\"done\"}\n")
		case "/fhir/smart-backend/ingestions":
			var req medscale.SMARTBackendIngestionRequest
			decodeBody(t, r, &req)
			if req.PollIntervalSeconds == nil || *req.PollIntervalSeconds != 0 {
				t.Fatalf("PollIntervalSeconds = %v, want explicit zero", req.PollIntervalSeconds)
			}
			w.Header().Set("Content-Type", "application/json")
			_, _ = io.WriteString(w, `{"job_id":"job-1","status":"queued"}`)
		case "/jobs":
			var req medscale.DeidentifyJobRequest
			decodeBody(t, r, &req)
			if req.Webhook == nil || req.Webhook.BackoffSeconds == nil || *req.Webhook.BackoffSeconds != 0 {
				t.Fatalf("Webhook = %+v, want an explicit zero-second backoff", req.Webhook)
			}
			w.Header().Set("Content-Type", "application/json")
			_, _ = io.WriteString(w, `{"id":"job-1","status":"queued"}`)
		default:
			t.Fatalf("unexpected path: %s", r.URL.Path)
		}
	})

	stream, err := client.ExtractPIIStream(context.Background(), medscale.PIIExtractStreamRequest{
		Text:                  "synthetic note",
		TokenizerContextChars: ptrInt(0),
	})
	if err != nil {
		t.Fatalf("ExtractPIIStream: %v", err)
	}
	if err := stream.Close(); err != nil {
		t.Fatalf("close ExtractPIIStream: %v", err)
	}
	if _, err := client.StartSMARTBackendIngestion(context.Background(), medscale.SMARTBackendIngestionRequest{
		FHIRBaseURL:         "https://fhir.example.com",
		TokenURL:            "https://fhir.example.com/token",
		ClientID:            "client-id",
		PrivateKeyPEM:       "synthetic-key",
		OutputDir:           "/tmp/medscale-output",
		PollIntervalSeconds: ptrFloat(0),
	}); err != nil {
		t.Fatalf("StartSMARTBackendIngestion: %v", err)
	}
	if _, err := client.CreateJob(context.Background(), medscale.DeidentifyJobRequest{
		Documents: []medscale.DeidentifyJobDocument{{Text: "synthetic note"}},
		Webhook: &medscale.JobWebhookRequest{
			URL:            "https://example.com/callback",
			Secret:         "synthetic-secret",
			BackoffSeconds: ptrFloat(0),
		},
	}); err != nil {
		t.Fatalf("CreateJob: %v", err)
	}
}

func TestLocalServeBearerTokenArrayLoadedModelsAndSkills(t *testing.T) {
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "Bearer test-local-token" {
			w.WriteHeader(http.StatusUnauthorized)
			_, _ = io.WriteString(w, `{"error":{"code":"unauthorized","message":"missing bearer token"}}`)
			return
		}
		w.Header().Set("Content-Type", "application/json")
		switch r.URL.Path {
		case "/models/loaded":
			_, _ = io.WriteString(w, `{"models":[{"pack_id":"p1","version":"1.0.0"}],"count":1,"max_models":4}`)
		case "/pii/deidentify":
			_, _ = io.WriteString(w, `{"original_text":"","deidentified_text":"","redacted_text":"Synthetic [EMAIL]","receipt_verified":true,"pii_entities":[],"method":"mask","timestamp":"","num_entities_redacted":0,"metadata":{},"audit_report":null}`)
		case "/analyze":
			_, _ = io.WriteString(w, `{"text":"note","entities":[],"sections":[{"heading":"ASSESSMENT"}],"model_name":"","timestamp":"","processing_time":null,"metadata":{}}`)
		case "/v1/skills":
			_, _ = io.WriteString(w, `{"skills":[{"slug":"clinical-notes"}]}`)
		case "/v1/skills/execute":
			_, _ = io.WriteString(w, `{"executed":true}`)
		case "/v1/agent/govern":
			_, _ = io.WriteString(w, `{"allowed":true}`)
		default:
			t.Fatalf("unexpected path: %s", r.URL.Path)
		}
	}))
	defer srv.Close()

	client, err := medscale.New(srv.URL, medscale.WithBearerToken("test-local-token"))
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	loaded, err := client.LoadedModels(context.Background())
	if err != nil {
		t.Fatalf("LoadedModels: %v", err)
	}
	if len(loaded.ModelEntries) != 1 || loaded.Count == nil || *loaded.Count != 1 {
		t.Fatalf("unexpected array LoadedModels = %+v", loaded)
	}
	deid, err := client.Deidentify(context.Background(), medscale.PIIDeidentifyRequest{Text: "jane@example.invalid"})
	if err != nil {
		t.Fatalf("Deidentify: %v", err)
	}
	if deid.RedactedText != "Synthetic [EMAIL]" || deid.ReceiptVerified == nil || !*deid.ReceiptVerified {
		t.Fatalf("unexpected Deidentify = %+v", deid)
	}
	analyzed, err := client.Analyze(context.Background(), medscale.AnalyzeRequest{Text: "ASSESSMENT: Stable"})
	if err != nil {
		t.Fatalf("Analyze: %v", err)
	}
	if len(analyzed.Sections) != 1 {
		t.Fatalf("unexpected Analyze sections = %+v", analyzed.Sections)
	}
	if _, err := client.Skills(context.Background()); err != nil {
		t.Fatalf("Skills: %v", err)
	}
	if _, err := client.ExecuteSkill(context.Background(), medscale.JSONObject{"slug": "clinical-notes"}); err != nil {
		t.Fatalf("ExecuteSkill: %v", err)
	}
	if _, err := client.GovernAgent(context.Background(), medscale.JSONObject{"operation": "validate_graph"}); err != nil {
		t.Fatalf("GovernAgent: %v", err)
	}
}
