use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_fulfillment::app::App;

use super::{ask, receipt_of::receipt_of};
use crate::requests::support::{call, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn posted_lines_of_a_vendor_come_in_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        for lines in [
            vec![(Fixture::PaperLine, "1"), (Fixture::ServiceLine, "1")],
            vec![(Fixture::PaperLine, "2")],
        ] {
            let (path, _) = receipt_of(&request, &token, &lines).await;
            let (status, resp) = call(
                &request,
                "POST",
                &format!("{path}/confirm"),
                &token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 200, "{resp}");
        }
        // A draft is left out.
        receipt_of(&request, &token, &[(Fixture::PaperLine, "3")]).await;
        let tenant = tenant.to_string();
        let vendor = Fixture::Vendor.uuid().to_string();

        let mut quantities = Vec::new();
        let mut token = String::new();
        for _ in 0..3 {
            let page = ask::posted(&ctx, &tenant, &vendor, 1, &token)
                .await
                .unwrap();
            quantities.extend(page.lines.into_iter().map(|line| line.quantity));
            token = page.next_page_token;
        }
        assert_eq!(quantities, vec!["1.00", "1.00", "2.00"]);
        assert!(token.is_empty());

        let all = ask::posted(&ctx, &tenant, &vendor, 0, "").await.unwrap();
        assert_eq!(all.lines.len(), 3);
        let other = Fixture::OtherVendor.uuid().to_string();
        let none = ask::posted(&ctx, &tenant, &other, 0, "").await.unwrap();
        assert!(none.lines.is_empty());
        let refused = ask::posted(&ctx, &tenant, &vendor, 0, "nonsense").await;
        assert_eq!(refused.unwrap_err().code(), Code::InvalidArgument);
    })
    .await;
}
