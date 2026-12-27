# Accounts API

Use the registry to identify the account and its authentication service. Use the Accounts client plugin to request a code update. An account that exists does not by itself authorize any action.

## Query an account

Send this query to the Accounts GraphQL endpoint, or prepare it using the schema from `GET /pql-schema` and send the packed request to `POST /pql`.

```graphql
query {
  getAccount(accountName: "alice") { accountNum authService }
}
```

A missing account returns null. `getAccounts(accountNames: [...])` preserves the order of the names. `accountNames` resolves numbers to registered spellings and accepts at most 64 at once. Use `accountsByPre(prefix: "al", first: 10)` with `pageInfo.endCursor` as the next `after` value. `frozenAccounts` shows saved authorities.

## Registration and authorization

`newNamed` accepts a complete registered name. `newAccount` accepts its numeric identity. The primary account controls creation of its own subaccounts. An ordinary registration must satisfy the platform’s name length and reserved prefix rules.

| Mode | Existing name |
| --- | --- |
| 0 | Keep the existing record. |
| 1 | Require the same authentication service. |
| 2 | Reject duplicates. |

Only Transact may advance transaction sequences. The current authentication service may invalidate an old authorization by advancing its sequence. Only Accounts may freeze and restore authorities. The [annotated actions](accounts.rs) include the parameter names, effects and sender requirements. The HTTP route has its [own schema](accounts-rpc.rs).

## Client API

The [client API](../rust/accounts-client-api/src/lib.rs) defines code replacement, approval, refusal and trust management. Inspect the requesting app and destination account before approving code. Use the [requests](../ui/src/queries/requests.graphql) and [trusted applications](../ui/src/queries/trusted.graphql) subscriptions to follow the signed-in session. When a session changes, release the old watches. A change in the published schema requires new readers.

PsiDE emits an API document next to each service schema and binds it to the exact schema bytes. Run **Build** before inspecting the updated action list.

## Publish a release in one transaction

The requesting plugin opens a shared transaction and calls `publish_into(tx, plan)`. The [typed plan](../rust/accounts-client-api/src/lib.rs) identifies the signed-in account, a single folder name under `/apps/<requesting app>/`, the 36-byte folder CID, up to two stored-code SHA-256 digests, the corresponding packed service schemas, and an optional listing. Supply the main service first, then its optional query service at `+1`. The query service must expose `serveSys`. For a pages-only release both arrays are empty.

The first call asks Home to show Accounts’ [release review](../ui/src/publication.ts). Only Accounts’ own view can read `publication(id)` and submit `answer_publication(id, allow)`. The view shows the stored-code and schema hashes, folder, account, requesting app, any routing change and listing. A request expires after five minutes. A change of account, network or plan invalidates the decision for the new request. Page and code trusts cannot approve a release.

On retry, Accounts consumes the exact decision. The broker binds the owner-authorized actions to the approved bytes. Files must append the matching staged-folder check, site update and publication hold. When the plan includes a listing, the App Store plugin must append that listing. Submit once after all participants have appended. A rejected listing aborts the same transaction as the code, schema and site changes. Staging occurred earlier and is still available for retry.

Ordinary page updates have their own approval and trust subscriptions in [page requests](../ui/src/queries/page-requests.graphql) and [trusted pages](../ui/src/queries/trusted-pages.graphql). They convey no release permission.
