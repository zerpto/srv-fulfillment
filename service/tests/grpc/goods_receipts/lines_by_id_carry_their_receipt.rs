use loco_rs::testing::prelude::*;
use sea_orm::EntityTrait;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_fulfillment::{app::App, models::goods_receipt_lines};
use zerpto_proto::fulfillment::v1::GoodsReceiptStatus;

use super::{ask, receipt_of::receipt_of};
use crate::requests::support::{call, token_for, Fixture, Stubs};

#[tokio::test]
#[serial]
async fn lines_by_id_carry_their_receipt() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let (path, _) = receipt_of(&request, &token, &[(Fixture::PaperLine, "60")]).await;
        let stored = goods_receipt_lines::Entity::find()
            .all(&ctx.db)
            .await
            .unwrap();
        let line = stored[0].id.to_string();
        let tenant = tenant.to_string();
        let stranger = Uuid::now_v7().to_string();

        let draft = ask::by_id(&ctx, &tenant, &[&line]).await.unwrap();
        assert_eq!(draft[0].status(), GoodsReceiptStatus::Draft);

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

        // An unknown and a prefixed id are left out.
        let prefixed = format!("grl-{line}");
        let found = ask::by_id(&ctx, &tenant, &[&line, &stranger, &prefixed])
            .await
            .unwrap();
        assert_eq!(found.len(), 1);
        let found = &found[0];
        assert_eq!(found.status(), GoodsReceiptStatus::Posted);
        assert_eq!(found.line_id, line);
        assert_eq!(
            found.goods_receipt_id,
            stored[0].goods_receipt_id.to_string()
        );
        assert_eq!(
            found.purchase_order_id,
            Fixture::PurchaseOrder.uuid().to_string()
        );
        assert_eq!(
            found.purchase_order_line_id,
            Fixture::PaperLine.uuid().to_string()
        );
        assert_eq!(found.item_id, Some(Fixture::Item.uuid().to_string()));
        assert_eq!(found.quantity, "60.00");
        assert_eq!(found.vendor_id, Fixture::Vendor.uuid().to_string());
        assert_eq!(resp["data"]["number"], found.goods_receipt_number.as_str());
        assert_eq!(resp["data"]["received_date"], found.received_date.as_str());

        assert!(ask::by_id(&ctx, &stranger, &[&line])
            .await
            .unwrap()
            .is_empty());
        let too_many = vec![line.as_str(); 501];
        let refused = ask::by_id(&ctx, &tenant, &too_many).await;
        assert_eq!(refused.unwrap_err().code(), Code::InvalidArgument);
    })
    .await;
}
