//! One exact release per Accounts review, including the optional listing.
mod common;
use accounts_client_plugin::api::{PublishPlan, PublishedReview};
use common::{needed, Host};
use psibase::{services::http_server, AccountNumber, Subaccount, ToServiceSchema};
use psio::{from_pssz, to_pssz};

fn plan(n: u8, listed: bool) -> PublishPlan {
    let mut folder_id = [42; 36];
    folder_id[..4].copy_from_slice(&[1, 0x70, 0x12, 32]);
    let schemas = (0..n)
        .map(|i| {
            let mut schema = http_server::Wrapper::schema();
            schema.service = AccountNumber::from_exact("alice")
                .unwrap()
                .with_subaccount(Subaccount(i));
            let f = schema.actions.pop_first().unwrap().1;
            schema.actions.clear();
            schema
                .actions
                .insert(if i == 0 { "run" } else { "serveSys" }.into(), f);
            to_pssz(&schema)
        })
        .collect();
    PublishPlan {
        account: "alice".into(),
        name: "release".into(),
        folder_id,
        code: (0..n).map(|i| [i + 1; 32]).collect(),
        schemas,
        listing: listed.then(|| ("Store".into(), "Shop with friends".into(), "Games".into())),
    }
}
fn submit(h: &mut Host, plan: &PublishPlan) -> Result<Vec<u8>, String> {
    h.call_on(
        "shop",
        "shop",
        "publish_into",
        to_pssz(&(9u64, plan.clone())),
    )
}
fn answer(h: &mut Host, id: &str, allow: bool) {
    h.view("answer_publication", to_pssz(&(id.to_string(), allow)))
        .unwrap();
}
#[test]
fn each_shape_requires_an_exact_one_time_decision() {
    for n in 0..=2 {
        for listed in [false, true] {
            let mut h = Host::start();
            let p = plan(n, listed);
            let id = needed(&submit(&mut h, &p).unwrap_err());
            assert_eq!(h.presented, [("request".to_string(), id.clone())]);
            assert!(id.starts_with("pub-") && id.len() == 36);
            assert!(id[4..]
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
            let data = to_pssz(&(id.clone(),));
            assert!(h
                .call_on("shop", "shop", "publication", data.clone())
                .is_err());
            let review: PublishedReview = from_pssz(&h.view("publication", data).unwrap()).unwrap();
            assert_eq!(review.app, "shop");
            assert_eq!(review.folder, "/apps/shop/release");
            assert_eq!(review.code.len(), n as usize);
            assert_eq!(review.schemas.len(), n as usize);
            assert_eq!(!review.title.is_empty(), listed);
            assert!(h.allowed.is_empty());
            answer(&mut h, &id, true);
            assert_eq!(h.dismissed, [id.clone()]);
            assert!(h.view("publication", to_pssz(&(id.clone(),))).is_err());
            assert!(h
                .view("answer_publication", to_pssz(&(id.clone(), true)))
                .is_err());
            submit(&mut h, &p).unwrap();
            assert_eq!(h.allowed.len(), 1);
            let (tx, actions, _) = &h.allowed[0];
            assert_eq!(*tx, 9);
            assert_eq!(actions.len(), 1);
            assert_eq!(actions[0].method, "publishPlan");
            let (count, has_card, values): (u8, bool, Vec<Vec<u8>>) =
                from_pssz(&actions[0].data).unwrap();
            assert_eq!((count, has_card), (n, listed));
            assert_eq!(values.len(), [4, 7, 12][n as usize] + usize::from(listed));
            if let Ok(dir) = std::env::var("PSIBASE_TEST_PUBLICATION_VECTORS") {
                std::fs::write(
                    std::path::PathBuf::from(dir).join(format!("{n}-{}.pssz", u8::from(listed))),
                    &actions[0].data,
                )
                .unwrap();
            }
            needed(&submit(&mut h, &p).unwrap_err());
            assert_eq!(h.allowed.len(), 1);
        }
    }
}
#[test]
fn no_standing_authority_or_reuse_for_edits_or_denials() {
    let mut h = Host::start();
    let mut p = plan(2, true);
    let id = needed(&submit(&mut h, &p).unwrap_err());
    assert!(h
        .call_on(
            "shop",
            "shop",
            "answer_publication",
            to_pssz(&(id.clone(), true))
        )
        .is_err());
    answer(&mut h, &id, true);
    p.listing.as_mut().unwrap().1.push('!');
    let changed = needed(&submit(&mut h, &p).unwrap_err());
    answer(&mut h, &changed, true);
    p.code[0][0] += 1;
    let changed = needed(&submit(&mut h, &p).unwrap_err());
    answer(&mut h, &changed, true);
    p.folder_id[4] += 1;
    let changed = needed(&submit(&mut h, &p).unwrap_err());
    answer(&mut h, &changed, false);
    assert_eq!(h.dismissed.last(), Some(&changed));
    assert!(submit(&mut h, &p).unwrap_err().contains("declined"));
    assert!(h.allowed.is_empty());
}
#[test]
fn rejects_bad_targets_schemas_and_callers_before_presenting() {
    let mut h = Host::start();
    let mut p = plan(2, true);
    assert!(h
        .call_on("other", "shop", "publish_into", to_pssz(&(9u64, p.clone())))
        .is_err());
    p.account = "other".into();
    assert!(submit(&mut h, &p).is_err());
    p.account = "alice".into();
    p.schemas.swap(0, 1);
    assert!(submit(&mut h, &p).is_err());
    p.schemas[0].clear();
    assert!(submit(&mut h, &p).is_err());
    assert!(h.allowed.is_empty() && h.presented.is_empty());
}
