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
