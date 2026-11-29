{{/*
Expand the chart name.
*/}}
{{- define "medscale-service.name" -}}
{{- default .Chart.Name .Values.nameOverride | trunc 63 | trimSuffix "-" -}}
{{- end -}}

{{/*
Create a fully qualified app name.
*/}}
{{- define "medscale-service.fullname" -}}
{{- if .Values.fullnameOverride -}}
{{- .Values.fullnameOverride | trunc 63 | trimSuffix "-" -}}
{{- else -}}
{{- $name := default .Chart.Name .Values.nameOverride -}}
{{- if contains $name .Release.Name -}}
{{- .Release.Name | trunc 63 | trimSuffix "-" -}}
{{- else -}}
{{- printf "%s-%s" .Release.Name $name | trunc 63 | trimSuffix "-" -}}
{{- end -}}
{{- end -}}
{{- end -}}

{{/*
Common labels.
*/}}
{{- define "medscale-service.labels" -}}
helm.sh/chart: {{ printf "%s-%s" .Chart.Name .Chart.Version | quote }}
app.kubernetes.io/name: {{ include "medscale-service.name" . | quote }}
app.kubernetes.io/instance: {{ .Release.Name | quote }}
app.kubernetes.io/version: {{ .Chart.AppVersion | quote }}
app.kubernetes.io/managed-by: {{ .Release.Service | quote }}
{{- end -}}

{{/*
Selector labels.
*/}}
{{- define "medscale-service.selectorLabels" -}}
app.kubernetes.io/name: {{ include "medscale-service.name" . | quote }}
app.kubernetes.io/instance: {{ .Release.Name | quote }}
{{- end -}}

{{/*
Name of the generated ConfigMap.
*/}}
{{- define "medscale-service.configMapName" -}}
{{- printf "%s-config" (include "medscale-service.fullname" .) -}}
{{- end -}}

{{/*
Name of the model-cache PVC.
*/}}
{{- define "medscale-service.modelCacheClaimName" -}}
{{- if .Values.persistence.existingClaim -}}
{{- .Values.persistence.existingClaim -}}
{{- else -}}
{{- printf "%s-model-cache" (include "medscale-service.fullname" .) -}}
{{- end -}}
{{- end -}}

{{- define "medscale-service.journeyArtifactClaimName" -}}
{{- if .Values.journey.artifacts.existingClaim -}}
{{- .Values.journey.artifacts.existingClaim -}}
{{- else -}}
{{- printf "%s-journey-artifacts" (include "medscale-service.fullname" .) -}}
{{- end -}}
{{- end -}}

{{- define "medscale-service.journeyWorkerName" -}}
{{- printf "%s-journey-worker" (include "medscale-service.fullname" .) -}}
{{- end -}}

{{/*
emptyDir volume source with an optional size limit. Renders `{}` when the
limit is empty so the volume source stays valid.
*/}}
{{- define "medscale-service.emptyDir" -}}
{{- $spec := dict -}}
{{- with .sizeLimit -}}
{{- $_ := set $spec "sizeLimit" (toString .) -}}
{{- end -}}
{{- toJson $spec -}}
{{- end -}}

{{/*
Replica mode: multi when more than one replica or an autoscaler can run.
*/}}
{{- define "medscale-service.replicaMode" -}}
{{- if or (gt (int .Values.replicaCount) 1) .Values.autoscaling.enabled -}}
multi
{{- else -}}
single
{{- end -}}
{{- end -}}

{{/*
Trusted hosts needed for loopback probes and in-cluster Service DNS.
*/}}
{{- define "medscale-service.trustedHosts" -}}
{{- $fullname := include "medscale-service.fullname" . -}}
{{- $hosts := list "localhost" "127.0.0.1" "[::1]" $fullname (printf "%s.%s" $fullname .Release.Namespace) (printf "%s.%s.svc" $fullname .Release.Namespace) (printf "%s.%s.svc.cluster.local" $fullname .Release.Namespace) -}}
{{- range .Values.config.trustedHosts -}}
{{- $hosts = append $hosts . -}}
{{- end -}}
{{- join "," (uniq $hosts) -}}
{{- end -}}

{{/*
Journey PostgreSQL TLS file paths. Only paths are rendered; certificate and key
contents stay in the operator-managed Secret.
*/}}
{{- define "medscale-service.journeyDatabaseTLSEnv" -}}
{{- $tls := .Values.journey.database.tls -}}
- name: MEDSCALE_JOURNEY_POSTGRES_SSLROOTCERT
  value: {{ printf "%s/%s" $tls.mountPath $tls.caKey | quote }}
{{- if $tls.clientCertKey }}
- name: MEDSCALE_JOURNEY_POSTGRES_SSLCERT
  value: {{ printf "%s/%s" $tls.mountPath $tls.clientCertKey | quote }}
{{- end }}
{{- if $tls.clientKeyKey }}
- name: MEDSCALE_JOURNEY_POSTGRES_SSLKEY
  value: {{ printf "%s/%s" $tls.mountPath $tls.clientKeyKey | quote }}
{{- end }}
{{- end -}}

{{- define "medscale-service.journeyDatabaseTLSVolumeMount" -}}
- name: journey-database-tls
  mountPath: {{ .Values.journey.database.tls.mountPath | quote }}
  readOnly: true
{{- end -}}

{{- define "medscale-service.journeyDatabaseTLSVolume" -}}
- name: journey-database-tls
  secret:
    secretName: {{ .Values.journey.database.tls.secretName | quote }}
{{- end -}}


{{/*
How the Journey DSN reaches containers: "file" (a read-only Secret volume plus
MEDSCALE_JOURNEY_POSTGRES_DSN_FILE) or "env" (a secretKeyRef environment value).
*/}}
{{- define "medscale-service.journeyDatabaseSource" -}}
{{- $source := default "file" .Values.journey.database.source -}}
{{- if not (has $source (list "file" "env")) -}}
{{- fail "journey.database.source must be \"file\" or \"env\"" -}}
{{- end -}}
{{- $source -}}
{{- end -}}

{{- define "medscale-service.journeyDatabaseEnv" -}}
{{- if eq (include "medscale-service.journeyDatabaseSource" .) "file" -}}
- name: MEDSCALE_JOURNEY_POSTGRES_DSN_FILE
  value: {{ printf "%s/dsn" (trimSuffix "/" .Values.journey.database.mountPath) | quote }}
{{- else -}}
- name: MEDSCALE_JOURNEY_POSTGRES_DSN
  valueFrom:
    secretKeyRef:
      name: {{ .Values.journey.database.secretName | quote }}
      key: {{ .Values.journey.database.secretKey | quote }}
{{- end -}}
{{- end -}}

{{- define "medscale-service.journeyDatabaseVolumeMount" -}}
{{- if eq (include "medscale-service.journeyDatabaseSource" .) "file" -}}
- name: journey-database
  mountPath: {{ .Values.journey.database.mountPath | quote }}
  readOnly: true
{{- end -}}
{{- end -}}

{{/*
Secret volumes are root-owned. With the pod fsGroup the kubelet makes the files
group-readable (0440); the service accepts group read for root-owned files only.
*/}}
{{- define "medscale-service.journeyDatabaseVolume" -}}
{{- if eq (include "medscale-service.journeyDatabaseSource" .) "file" -}}
- name: journey-database
  secret:
    secretName: {{ .Values.journey.database.secretName | quote }}
    defaultMode: 0440
    items:
      - key: {{ .Values.journey.database.secretKey | quote }}
        path: dsn
{{- end -}}
{{- end -}}

{{/*
Validate one secretFiles entry and return its mount directory.
*/}}
{{- define "medscale-service.secretFileDir" -}}
{{- $env := required "secretFiles[].env is required" .item.env -}}
{{- if not (regexMatch "^[A-Z][A-Z0-9_]*$" $env) -}}
{{- fail "secretFiles[].env must be an upper-case environment variable name" -}}
{{- end -}}
{{- if hasSuffix "_FILE" $env -}}
{{- fail "secretFiles[].env names the credential setting without the _FILE suffix" -}}
{{- end -}}
{{- $_ := required "secretFiles[].secretName is required" .item.secretName -}}
{{- $_ = required "secretFiles[].secretKey is required" .item.secretKey -}}
{{- printf "%s/%s" (trimSuffix "/" .root.Values.secretFilesMountPath) (lower $env | replace "_" "-") -}}
{{- end -}}

{{- define "medscale-service.secretFileEnv" -}}
{{- range $item := .Values.secretFiles }}
- name: {{ printf "%s_FILE" $item.env }}
  value: {{ printf "%s/value" (include "medscale-service.secretFileDir" (dict "root" $ "item" $item)) | quote }}
{{- end }}
{{- end -}}

{{- define "medscale-service.secretFileVolumeMounts" -}}
{{- range $index, $item := .Values.secretFiles }}
- name: {{ printf "secret-file-%d" $index }}
  mountPath: {{ include "medscale-service.secretFileDir" (dict "root" $ "item" $item) | quote }}
  readOnly: true
{{- end }}
{{- end -}}

{{- define "medscale-service.secretFileVolumes" -}}
{{- range $index, $item := .Values.secretFiles }}
- name: {{ printf "secret-file-%d" $index }}
  secret:
    secretName: {{ $item.secretName | quote }}
    defaultMode: 0440
    items:
      - key: {{ $item.secretKey | quote }}
        path: value
{{- end }}
{{- end -}}
