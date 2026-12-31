# Inspect a synthetic FHIR bundle and resolve a MedScale catalog alias

This local example inventories resource types in a fictional FHIR R4 collection and looks up a
`medscale/<slug>` alias in the checked-in model catalog, using the TypeScript SDK's identity helper.
It does not validate FHIR profiles, process real records, download model weights, or run inference.
The local catalog's upstream identity is kept separate from the MedScale alias.

## Run from a repository checkout

With Node.js and the TypeScript compiler (`tsc`) on your PATH:

```sh
(cd integrations/medscale-sdk-ts && npm test)
node examples/ts-sdk-synthetic-fhir.mjs
```

The example prints two `Basic` resources, one `Organization`, and the catalog alias
`medscale/anatomy-medium-209m` with its upstream repository ID. Both `modelDownloaded`
and `modelExecuted` are false. The example itself makes no network requests and needs no token
or running MedScale server.

Pass another existing catalog alias as the first argument to look it up. An unknown alias exits
nonzero, rather than guessing the model or silently choosing another one.
