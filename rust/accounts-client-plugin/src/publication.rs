//! Explicit single-use publication approval. Page-only standing trust never
//! permits installation, routing, a storage update or a public listing.
use super::{
    api::{self, PublishPlan, PublishedReview},
    hex, own_view_only, random_bytes,
};
use psibase::{
    files_format::{self, Cid},
    services::{accounts, auth_delegate, http_server, ipfs, packages, setcode},
    AccountNumber, ServiceSchema, ServiceWrapper, Subaccount, SITE_KIND,
};
use psibase_client_plugin::{self as pcp, envelope, host, kind, table, Error, Result, Table};
use psio::{JsonText, PsszPack, PsszUnpack, ToPsszSchema};

#[derive(Clone, Debug, Default, PartialEq, Eq, PsszPack, PsszUnpack, ToPsszSchema, JsonText)]
pub(super) struct Decision {
    pub review: PublishedReview,
    chain: String,
    created: u64,
    allow: Option<bool>,
    // Bind even the actions which are derived from the fields on screen.
    digest: [u8; 32],
}
table!(Decision as "AtomicPublication", persistent, String, |d| d.review.account.clone());

fn refused() -> Error {
    Error::of(
        kind::REFUSED,
        "This publication request is invalid, expired or already used.",
    )
}
impl Decision {
    fn current(&self) -> bool {
        let now = pcp::now_ms();
        self.chain == pcp::rt::chain()
            && self.review.account == host::user()
            && self.created <= now
            && now - self.created < 300_000
    }
}

pub(super) async fn pending(id: &str) -> Result<Decision> {
    own_view_only()?;
    Table::<Decision>::new()
        .get(&host::user())
        .await?
        .filter(|d| d.current() && d.allow.is_none() && d.review.id == id)
        .ok_or_else(refused)
}
pub(super) async fn answer(id: &str, allow: bool) -> Result<()> {
    let old = pending(id).await?;
    let mut next = old.clone();
    next.allow = Some(allow);
    if !Table::<Decision>::new().put_if(&next, Some(&old)).await? {
        return Err(refused());
    }
    let _ = host::dismiss(id.to_string()).await;
    let _ = host::dismiss_to(id.to_string(), old.review.app, "/").await;
    Ok(())
}

/// Supply argument bytes only. The broker assigns the services and methods
/// and requires the real Files and App Store plugins to append the exact tail.
fn prepare(app: &str, plan: PublishPlan) -> Result<(PublishedReview, Vec<u8>)> {
    let owner = AccountNumber::from_exact(&plan.account).map_err(|_| refused())?;
    let n = plan.code.len();
    if owner.value == 0
        || owner.is_subaccount()
        || n > 2
        || n != plan.schemas.len()
        || plan.schemas.iter().map(Vec::len).sum::<usize>() > 256 * 1024
        || plan.code.contains(&[0; 32])
        || files_format::name_fault(&plan.name).is_some()
        || plan.name.starts_with('.')
        || plan.name.trim() != plan.name
        || plan.name.contains(['/', '\\', ':'])
    {
        return Err(refused());
    }
    let id = Cid::from_bytes(&plan.folder_id)
        .filter(|id| !id.is_raw() && id.digest != [0; 32])
        .ok_or_else(refused)?;
    let cid = id.to_string();
    let folder = format!("/apps/{app}/{}", plan.name);
    let mut args = Vec::new();
    if n == 2 {
        let query = owner.with_subaccount(Subaccount(1));
        args.push(
            accounts::Wrapper::pack_from(owner)
                .preapproveAcc(query)
                .rawData,
        );
        args.push(
            auth_delegate::Wrapper::pack_from(owner)
                .newAccount(query, owner, accounts::NewAccountMode::MatchExisting)
                .rawData,
        );
        args.push(
            http_server::Wrapper::pack_from(owner)
                .registerServer(query)
                .rawData,
        );
    }
    let mut files = Vec::new();
    for (sub, hash) in plan.code.iter().enumerate() {
        let account = owner.with_subaccount(Subaccount(sub as u8));
        args.push(
            setcode::Wrapper::pack_from(owner)
                .authCode(account, *hash, 0, 0)
                .rawData,
        );
        files.push(ipfs::CodeFile {
            sub: sub as u8,
            name: ["server/service.wasm", "server/query.wasm"][sub].into(),
        });
    }
    if n > 0 {
        args.push(
            ipfs::Wrapper::pack_from(owner)
                .deploy(folder.clone(), files, false)
                .rawData,
        );
    }
    for (sub, bytes) in plan.schemas.iter().enumerate() {
        let schema: ServiceSchema = psio::from_pssz(bytes).map_err(|_| refused())?;
        let target = owner.with_subaccount(Subaccount(sub as u8));
        if schema.service != target
            || psio::to_pssz(&schema) != *bytes
            || (sub == 1 && !schema.actions.contains_key("serveSys"))
        {
            return Err(refused());
        }
        let action = packages::Wrapper::pack_from(target).setSchema(schema);
        args.push(
            if sub == 0 {
                action
            } else {
                auth_delegate::Wrapper::pack_from(owner).actAs(target, vec![action])
            }
            .rawData,
        );
    }
    args.push(
        setcode::Wrapper::pack_from(owner)
            .setEntry(owner, SITE_KIND, id.digest)
            .rawData,
    );
    args.push(
        ipfs::Wrapper::pack_from(owner)
            .setPathIf(folder.clone(), cid.clone(), Some(cid.clone()))
            .rawData,
    );
    args.push(
        ipfs::Wrapper::pack_from(owner)
            .deploy(folder.clone(), vec![], true)
            .rawData,
    );
    args.push(ipfs::Wrapper::pack_from(owner).followEntry(owner).rawData);
    let listed = plan.listing.is_some();
    let (title, summary, category) = plan.listing.unwrap_or_default();
    if listed {
        if title.is_empty()
            || title.len() > 40
            || summary.len() > 100
            || category.is_empty()
            || category.len() > 32
            || [&title, &summary, &category]
                .iter()
                .any(|s| s.chars().any(char::is_control))
        {
            return Err(refused());
        }
        args.push(psio::to_pssz(&(
            "/site".to_string(),
            title.clone(),
            summary.clone(),
            category.clone(),
        )));
    }
    let review = PublishedReview {
        id: String::new(),
        app: app.into(),
        account: plan.account,
        folder,
        cid,
        title,
        summary,
        category,
        code: plan.code.iter().map(|v| hex(v)).collect(),
        schemas: plan
            .schemas
            .iter()
            .map(|s| hex(&files_format::sha256(s)))
            .collect(),
    };
    Ok((review, psio::to_pssz(&(n as u8, listed, args))))
}

pub(super) async fn request(tx: u64, plan: PublishPlan) -> Result<()> {
    let app = host::sender();
    if host::service() != api::SERVICE
        || app != host::origin()
        || !envelope::valid_app(&app)
        || app == api::SERVICE
        || app == envelope::HOST
        || host::user() != plan.account
        || pcp::rt::chain().is_empty()
    {
        return Err(refused());
    }
    let (mut review, data) = prepare(&app, plan)?;
    let digest = files_format::sha256(&data);
    let table = Table::<Decision>::new();
    let previous = table.get(&review.account).await?;
    if let Some(old) = &previous {
        review.id.clone_from(&old.review.id);
        if old.current() && old.review == review && old.digest == digest {
            let Some(allow) = old.allow else {
                return present(review.id).await;
            };
            if !table.erase_if(&review.account, old).await? || !old.current() {
                return Err(refused());
            }
            if !allow {
                return Err(Error::of(kind::DECLINED, "Publication declined."));
            }
            return host::join_transaction(tx)
                .add_allowed("publishPlan", data, host::Allowed::Once)
                .await;
        }
    }
    review.id = format!("pub-{}", hex(&random_bytes()?));
    let decision = Decision {
        review,
        digest,
        chain: pcp::rt::chain(),
        created: pcp::now_ms(),
        allow: None,
    };
    if !table.put_if(&decision, previous.as_ref()).await? {
        return Err(refused());
    }
    present(decision.review.id).await
}

async fn present(id: String) -> Result<()> {
    let _ = host::present("request", id.clone()).await;
    Err(Error::needs_user(
        api::SERVICE,
        &id,
        "Review this deployment in Accounts.",
    ))
}
