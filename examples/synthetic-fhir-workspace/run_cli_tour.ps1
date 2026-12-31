param(
  [string]$MedscaleBin = "medscale"
)

$ErrorActionPreference = "Stop"

function Invoke-MedScaleStep {
  param(
    [string]$Label,
    [string[]]$StepArgs
  )
  Write-Host "=== $Label ==="
  & $MedscaleBin @StepArgs
  if ($LASTEXITCODE -ne 0) {
    throw "Step '$Label' exited with code $LASTEXITCODE"
  }
}

Invoke-MedScaleStep -Label "CLI Version" -StepArgs @("--version")
Invoke-MedScaleStep -Label "Runtime Status (JSON)" -StepArgs @("status", "--json")
Invoke-MedScaleStep -Label "Capabilities Parity (JSON)" -StepArgs @("capabilities", "--json")
Invoke-MedScaleStep -Label "Catalog Alias Resolution (medscale/ner-anatomy-pubmed-v2-109m)" -StepArgs @("packs", "card", "--model", "medscale/ner-anatomy-pubmed-v2-109m", "--json")

Write-Host "PASS: MedScale CLI onboarding tour completed."
