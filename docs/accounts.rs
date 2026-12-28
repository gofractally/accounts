/// @action exists
/// @brief Check whether a name has an account row.
/// @param name Account number to look up.
/// @auth Any caller.
/// @return True if the account exists.
/// @example {"name": "alice"}
fn exists() {}

/// @action freeze
/// @brief Save the current authority and set it to auth-none.
/// @param accounts Accounts affected by the change.
/// @param memo Optional note for each history event.
/// @auth Only the Accounts service.
/// @return No value. Repeating the same operation leaves the current state intact.
fn freeze() {}

/// @action getAccount
/// @brief Read the stored authentication and sequence state.
/// @param name Account number to read.
/// @auth Any caller.
/// @return The account row, or null when no row exists.
/// @example {"name": "alice"}
fn getAccount() {}

/// @action getAuthOf
/// @brief Find the service responsible for authorizing an account.
/// @param account Existing account whose authority is requested.
/// @auth Any caller.
/// @return Authentication service. A missing account aborts the action.
/// @example {"account": "alice"}
fn getAuthOf() {}

/// @action incAuthSeq
/// @brief Increment the authorization sequence after an authority change.
/// @param name Account whose authority changed.
/// @auth The current authentication service of the named account.
/// @return No value. An unmatched sender or missing row leaves the sequence unchanged.
fn incAuthSeq() {}

/// @action init
/// @brief Initialize the account registry during boot.
/// @auth Only the Accounts service at initialization.
/// @return No value. Do not replay this during an upgrade.
fn init() {}

/// @action newAccount
/// @brief Allocate an account using its account number.
/// @param name Account number to register.
/// @param authService Existing authentication service for the account.
/// @param mode 0 keeps it, 1 requires a matching authority, 2 requires a new account.
/// @auth The primary account creates its subaccounts. Ordinary callers must follow length and reserved-name rules.
/// @return True for a new row. An accepted existing row returns false.
fn newAccount() {}

/// @action newNamed
/// @brief Allocate an account using its registered spelling. Use this for names stored by hash.
/// @param name Full name to preserve in the name index.
/// @param authService Existing authentication service for the account.
/// @param mode 0 keeps it, 1 requires a matching authority, 2 requires a new account.
/// @auth The primary account creates its subaccounts. Ordinary callers must follow length and reserved-name rules.
/// @return True for a new row. An accepted existing row returns false.
/// @example {"name": "exampleuser", "authService": "auth-sig", "mode": 2}
fn newNamed() {}

/// @action preapproveAcc
/// @brief Preapprove an account name for allocation.
/// @param name Name to exempt from the usual allocation checks.
/// @auth The primary account preapproves its own subaccounts. Only Accounts may preapprove a primary name.
/// @return No value.
fn preapproveAcc() {}

/// @action setAuthServ
/// @brief Change which service checks actions for the sender.
/// @param authService Authentication service to assign.
/// @auth The account requesting its own change.
/// @return No value. The new authentication service must accept this account.
fn setAuthServ() {}

/// @action unfreeze
/// @brief Restore the previous authority of each frozen account.
/// @param accounts Accounts affected by the change.
/// @param memo Optional note for each history event.
/// @auth Only the Accounts service.
/// @return No value. Repeating the same operation leaves the current state intact.
fn unfreeze() {}

/// @action useTxSeq
/// @brief Advance a transaction sequence and prevent reuse.
/// @param account Account submitting the transaction.
/// @param sequence New sequence, strictly greater than the recorded value.
/// @auth Only Transact.
/// @return The authentication service. An unknown account or a stale sequence aborts.
fn useTxSeq() {}

/// @type AccountNumber
/// @brief Numeric identity of a Psibase account.
struct AccountNumber;

/// @type Account
/// @brief Stored registry entry.
/// @field accountNum Unique account identifier.
/// @field authService Service that authorizes actions.
/// @field authSequence Counter of changes to the authorization state.
/// @field txSequence Last transaction sequence accepted.
/// @field fullName Packed registered name of the primary account.
struct Account;

/// @type AccountsStatus
/// @brief Registry statistics.
/// @field totalAccounts Number of registered accounts.
struct AccountsStatus;

/// @type FrozenAccount
/// @brief Authority saved while the account is frozen.
/// @field account Account whose authority is suspended.
/// @field authService Previous service restored on unfreeze.
struct FrozenAccount;
