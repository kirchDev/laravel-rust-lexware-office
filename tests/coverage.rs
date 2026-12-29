mod common;

use futures_util::TryStreamExt;
use laravel::http::{Method, client};
use laravel::testing::prelude::*;
use laravel_lexware_office::{
    Client, LexwareOfficeException as Error, Result,
    data::{
        ActionResult, DeliveryNote, DownloadedFile, Dunning, OrderConfirmation, PaymentItem,
        Record, Voucher,
    },
    enums::{
        CountryTaxClassification, DistanceSalesPrinciple, ExecutionInterval, ExecutionStatus,
        MediaType, PaymentItemType, PaymentStatus, PostingCategoryType, RecurringTemplateSort,
        SortDirection, TaxType, VoucherStatus, VoucherType, VoucherlistSort,
    },
    resources::{RecurringTemplateFilters, VoucherlistFilters},
};
use serde_json::{Value, json};

use common::{BASE, ID, fake, fixture, response};

fn record<T: Record>(fixture_name: &str) -> T {
    T::from_json(fixture(&format!("{fixture_name}.json"))).unwrap()
}

fn assert_request(request: &client::Request, method: Method, path: &str) {
    assert_eq!(request.method(), method);
    assert_eq!(request.url(), format!("{BASE}/{path}"));
}

fn sent_query(request: &client::Request) -> Vec<(String, String)> {
    url::Url::parse(request.url())
        .unwrap()
        .query_pairs()
        .into_owned()
        .collect()
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    expected
        .iter()
        .map(|&(key, value)| (key.to_owned(), value.to_owned()))
        .collect()
}

fn assert_invalid<T: std::fmt::Debug>(result: Result<T>) {
    assert!(
        matches!(result, Err(Error::InvalidArgument(_))),
        "{result:?}"
    );
}

#[laravel::test(app = common::create)]
async fn reads_the_additional_vouchers_and_templates_by_id(_app: Application) {
    let paths = [
        "order-confirmations",
        "delivery-notes",
        "down-payment-invoices",
        "dunnings",
        "recurring-templates",
        "vouchers",
    ];
    let fake = fake(paths.iter().fold(client::sequence(), |seq, path| {
        seq.push(response(&format!("{path}-get"), 200))
    }));
    let sdk = Client::resolve().await.unwrap();
    let ids = [
        sdk.order_confirmations().get(ID).await.unwrap().id.unwrap(),
        sdk.delivery_notes().get(ID).await.unwrap().id.unwrap(),
        sdk.down_payment_invoices().get(ID).await.unwrap().id,
        sdk.dunnings().get(ID).await.unwrap().id.unwrap(),
        sdk.recurring_templates().get(ID).await.unwrap().id,
        sdk.vouchers().get(ID).await.unwrap().id.unwrap(),
    ];

    fake.assert_sent_count(6);
    for ((path, id), request) in paths.into_iter().zip(ids).zip(fake.sent()) {
        assert_request(&request, Method::GET, &format!("{path}/{ID}"));
        assert_eq!(id, common::json(&format!("{path}-get"))["id"]);
    }
}

fn assert_created(request: &client::Request, result: &ActionResult, path: &str, query: &str) {
    assert_request(request, Method::POST, &format!("{path}{query}"));
    let mut expected = common::json(&format!("{path}-create-request"));
    expected.as_object_mut().unwrap().remove("archived");
    if path == "dunnings" {
        let price = expected["totalPrice"].as_object_mut().unwrap();
        for key in ["totalNetAmount", "totalGrossAmount", "totalTaxAmount"] {
            price.remove(key);
        }
    }
    if path == "delivery-notes" {
        for item in expected["lineItems"].as_array_mut().unwrap() {
            let item = item.as_object_mut().unwrap();
            if item.get("unitPrice").is_some_and(Value::is_null) {
                item.remove("unitPrice");
            }
        }
    }
    assert_eq!(request.json::<Value>().unwrap(), expected, "{path}");
    assert_eq!(
        result.id,
        common::json(&format!("{path}-create-response"))["id"]
    );
}

#[laravel::test(app = common::create)]
async fn creates_the_additional_vouchers_from_the_documented_body(_app: Application) {
    let paths = [
        "order-confirmations",
        "delivery-notes",
        "delivery-notes",
        "dunnings",
        "vouchers",
    ];
    let fake = fake(paths.iter().fold(client::sequence(), |seq, path| {
        seq.push(response(&format!("{path}-create-response"), 201))
    }));
    let sdk = Client::resolve().await.unwrap();
    let order_confirmation: OrderConfirmation = record("order-confirmations-create-request");
    let delivery_note: DeliveryNote = record("delivery-notes-create-request");
    let dunning: Dunning = record("dunnings-create-request");
    let voucher: Voucher = record("vouchers-create-request");
    let results = [
        sdk.order_confirmations()
            .create(&order_confirmation, true, Some(ID))
            .await
            .unwrap(),
        sdk.delivery_notes()
            .create(&delivery_note, true, Some(ID))
            .await
            .unwrap(),
        sdk.delivery_notes()
            .create(&delivery_note, false, None)
            .await
            .unwrap(),
        sdk.dunnings().create(&dunning, ID).await.unwrap(),
        sdk.vouchers().create(&voucher).await.unwrap(),
    ];

    let finalized = format!("?finalize=true&precedingSalesVoucherId={ID}");
    let preceding = format!("?precedingSalesVoucherId={ID}");
    let queries = [&finalized, &finalized, "", &preceding, ""];
    fake.assert_sent_count(5);
    for (((path, query), result), request) in paths
        .into_iter()
        .zip(queries)
        .zip(&results)
        .zip(fake.sent())
    {
        assert_created(&request, result, path, query);
    }
}

#[laravel::test(app = common::create)]
async fn downloads_the_additional_sales_vouchers_from_their_file_endpoint(_app: Application) {
    let paths = [
        "order-confirmations",
        "delivery-notes",
        "down-payment-invoices",
        "dunnings",
    ];
    let fake = fake(paths.iter().fold(client::sequence(), |seq, _| {
        seq.push(
            client::response()
                .body("pdf")
                .header("Content-Type", "application/pdf"),
        )
    }));
    let sdk = Client::resolve().await.unwrap();
    let pdf = MediaType::Pdf;
    let files: [DownloadedFile; 4] = [
        sdk.order_confirmations().download(ID, pdf).await.unwrap(),
        sdk.delivery_notes().download(ID, pdf).await.unwrap(),
        sdk.down_payment_invoices().download(ID, pdf).await.unwrap(),
        sdk.dunnings().download(ID, pdf).await.unwrap(),
    ];

    fake.assert_sent_count(4);
    for ((path, file), request) in paths.into_iter().zip(files).zip(fake.sent()) {
        assert_request(&request, Method::GET, &format!("{path}/{ID}/file"));
        assert_eq!(request.header("accept"), Some("application/pdf"));
        assert_eq!(file.contents, b"pdf");
        assert_eq!(file.content_type, "application/pdf");
    }
}

#[laravel::test(app = common::create)]
async fn rejects_a_dunning_without_invoice_and_unsupported_line_items(_app: Application) {
    fn changed<T: Record>(path: &str, field: &str, value: Value) -> T {
        let mut body = common::json(&format!("{path}-create-request"));
        body["lineItems"][0][field] = value;
        T::from_json(body.to_string()).unwrap()
    }

    let fake = client::fake().prevent_stray_requests();
    let sdk = Client::resolve().await.unwrap();
    let dunning = record("dunnings-create-request");
    for id in ["", "invalid"] {
        assert_invalid(sdk.dunnings().create(&dunning, id).await);
    }
    for (field, value) in [("discountPercentage", json!(0)), ("optional", json!(false))] {
        let note = changed("delivery-notes", field, value);
        assert_invalid(sdk.delivery_notes().create(&note, false, None).await);
    }
    let order = changed("order-confirmations", "subItems", json!([]));
    assert_invalid(sdk.order_confirmations().create(&order, false, None).await);
    let dunning = changed("dunnings", "alternative", json!(false));
    assert_invalid(sdk.dunnings().create(&dunning, ID).await);
    fake.assert_nothing_sent();
}

#[laravel::test(app = common::create)]
async fn reads_the_unpaged_reference_lists(_app: Application) {
    let paths = [
        "countries",
        "payment-conditions",
        "posting-categories",
        "print-layouts",
    ];
    let fake = fake(paths.iter().fold(client::sequence(), |seq, path| {
        seq.push(response(&format!("{path}-list"), 200))
    }));
    let sdk = Client::resolve().await.unwrap();
    let countries = sdk.countries().list().await.unwrap();
    let conditions = sdk.payment_conditions().list().await.unwrap();
    let categories = sdk.posting_categories().list().await.unwrap();
    let layouts = sdk.print_layouts().list().await.unwrap();

    let counts = [
        countries.len(),
        conditions.len(),
        categories.len(),
        layouts.len(),
    ];
    fake.assert_sent_count(4);
    for ((path, count), request) in paths.into_iter().zip(counts).zip(fake.sent()) {
        assert_request(&request, Method::GET, path);
        let expected = common::json(&format!("{path}-list"));
        assert_eq!(count, expected.as_array().unwrap().len());
    }
    assert_eq!(
        countries
            .iter()
            .map(|country| country.tax_classification)
            .collect::<Vec<_>>(),
        [
            CountryTaxClassification::Germany,
            CountryTaxClassification::IntraCommunity,
            CountryTaxClassification::ThirdPartyCountry,
        ]
    );
    assert_eq!(
        serde_json::to_value(&countries).unwrap(),
        common::json("countries-list")
    );
    assert_eq!(categories[0].r#type, PostingCategoryType::Outgo);
    let discount = conditions[1].payment_discount_conditions.as_ref().unwrap();
    assert_eq!(
        discount.discount_percentage.as_ref().unwrap().as_str(),
        "3.00"
    );
    assert!(layouts[0].default);
}

#[laravel::test(app = common::create)]
async fn a_malformed_reference_list_retains_the_status(_app: Application) {
    let bodies = ["{}", "text", "[1]", "[[]]", "[{}]"];
    let _fake = fake(bodies.iter().fold(client::sequence(), |seq, body| {
        seq.push(client::response().status(203).body(*body))
    }));
    let sdk = Client::resolve().await.unwrap();
    for body in bodies {
        let result = sdk.countries().list().await;
        assert!(
            matches!(result, Err(Error::MalformedResponse { status: 203, .. })),
            "{body}"
        );
    }
}

#[laravel::test(app = common::create)]
async fn reads_the_profile(_app: Application) {
    let mut destination = common::json("profile-get");
    destination["distanceSalesPrinciple"] = json!("DESTINATION");
    let fake = fake(
        client::sequence()
            .push(response("profile-get", 200))
            .push(client::response().json(destination)),
    );
    let sdk = Client::resolve().await.unwrap();
    let profile = sdk.profile().get().await.unwrap();
    assert_request(&fake.sent()[0], Method::GET, "profile");
    assert_eq!(
        profile.created.user_email,
        common::json("profile-get")["created"]["userEmail"]
    );
    assert_eq!(profile.tax_type, TaxType::Net);
    assert_eq!(profile.distance_sales_principle, None);
    assert_eq!(
        profile.business_features.unwrap(),
        ["INVOICING", "INVOICING_PRO", "BOOKKEEPING"]
    );
    assert_eq!(
        sdk.profile().get().await.unwrap().distance_sales_principle,
        Some(DistanceSalesPrinciple::Destination)
    );
}

#[laravel::test(app = common::create)]
async fn only_the_open_amount_of_a_payment_may_be_quoted(_app: Application) {
    let amounts = [
        (r#""1337.00""#, "1337.00"),
        ("200.00", "200.00"),
        ("0", "0"),
    ];
    let body = |amount| fixture("payments-get.json").replace(r#""1337.00""#, amount);
    let sequence = amounts.iter().fold(client::sequence(), |seq, (amount, _)| {
        seq.push(client::response().body(body(amount)))
    });
    let fake = fake(sequence.push(client::response().body(body(r#""open""#))));
    let sdk = Client::resolve().await.unwrap();
    for (_, expected) in amounts {
        let payment = sdk.payments().get(ID).await.unwrap();
        assert_eq!(payment.open_amount.as_str(), expected);
        assert_eq!(payment.payment_status, PaymentStatus::OpenRevenue);
        assert_eq!(payment.voucher_type, VoucherType::SalesInvoice);
        let item = &payment.payment_items.unwrap()[1];
        assert_eq!(item.amount.as_str(), "39.99");
        assert_eq!(item.payment_item_type, PaymentItemType::ManualPayment);
    }
    assert!(matches!(
        sdk.payments().get(ID).await,
        Err(Error::MalformedResponse { status: 200, .. })
    ));
    for request in fake.sent() {
        assert_request(&request, Method::GET, &format!("payments/{ID}"));
    }
    assert!(
        PaymentItem::from_json(
            r#"{"paymentItemType":"cashDiscount","postingDate":"2023","amount":"1","currency":"EUR"}"#
        )
        .is_err()
    );
}

#[laravel::test(app = common::create)]
async fn sorts_recurring_templates_and_reads_the_reduced_list_entries(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(response("recurring-templates-list", 200))
            .push(response("recurring-templates-list", 200)),
    );
    let sdk = Client::resolve().await.unwrap();
    let sorted = sdk
        .recurring_templates()
        .list(RecurringTemplateFilters {
            sort: Some(RecurringTemplateSort::NextExecutionDate),
            direction: SortDirection::Ascending,
            size: 1,
        })
        .unwrap();
    let templates: Vec<_> = sorted.stream().try_collect().await.unwrap();
    assert_eq!(templates[0].line_items, None);
    let settings = &templates[0].recurring_template_settings;
    assert_eq!(settings.execution_interval, ExecutionInterval::Quarterly);
    assert_eq!(settings.execution_status, ExecutionStatus::Paused);

    let unsorted = sdk
        .recurring_templates()
        .list(RecurringTemplateFilters::default())
        .unwrap();
    unsorted.stream().try_collect::<Vec<_>>().await.unwrap();
    let requests = fake.sent();
    assert_eq!(
        sent_query(&requests[0]),
        pairs(&[
            ("sort", "nextExecutionDate,ASC"),
            ("page", "0"),
            ("size", "1"),
        ])
    );
    assert_eq!(
        sent_query(&requests[1]),
        pairs(&[("page", "0"), ("size", "25")])
    );
}

#[laravel::test(app = common::create)]
async fn queries_every_voucher_by_default_and_sends_each_filter_once(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(response("voucherlist-list", 200))
            .push(response("voucherlist-list", 200)),
    );
    let sdk = Client::resolve().await.unwrap();
    let every = sdk
        .voucherlist()
        .list(VoucherlistFilters::default())
        .unwrap();
    let entries: Vec<_> = every.stream().try_collect().await.unwrap();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].contact_id, None);
    assert_eq!(entries[0].open_amount.as_ref().unwrap().as_str(), "80.04");
    assert_eq!(entries[2].voucher_status, "overdue");

    let filtered = sdk
        .voucherlist()
        .list(VoucherlistFilters {
            types: vec![VoucherType::PurchaseInvoice, VoucherType::Invoice],
            statuses: vec![VoucherStatus::Open, VoucherStatus::SepaDebit],
            archived: Some(false),
            contact_id: Some(ID.into()),
            voucher_date_from: Some("2023-01-01".into()),
            voucher_date_to: Some("2023-01-31".into()),
            created_date_from: Some("2023-02-01".into()),
            created_date_to: Some("2023-02-28".into()),
            updated_date_from: Some("2023-03-01".into()),
            updated_date_to: Some("2023-03-31".into()),
            voucher_number: Some("A & <B>".into()),
            sort: Some(VoucherlistSort::VoucherNumber),
            direction: SortDirection::Ascending,
            size: 250,
        })
        .unwrap();
    filtered.stream().try_collect::<Vec<_>>().await.unwrap();

    let requests = fake.sent();
    assert_eq!(
        sent_query(&requests[0]),
        pairs(&[
            ("voucherType", "any"),
            ("voucherStatus", "any"),
            ("page", "0"),
            ("size", "25"),
        ])
    );
    assert_eq!(
        sent_query(&requests[1]),
        pairs(&[
            ("voucherType", "purchaseinvoice,invoice"),
            ("voucherStatus", "open,sepadebit"),
            ("archived", "false"),
            ("contactId", ID),
            ("voucherDateFrom", "2023-01-01"),
            ("voucherDateTo", "2023-01-31"),
            ("createdDateFrom", "2023-02-01"),
            ("createdDateTo", "2023-02-28"),
            ("updatedDateFrom", "2023-03-01"),
            ("updatedDateTo", "2023-03-31"),
            ("voucherNumber", "A &amp; &lt;B&gt;"),
            ("sort", "voucherNumber,ASC"),
            ("page", "0"),
            ("size", "250"),
        ])
    );
}

#[laravel::test(app = common::create)]
async fn voucherlist_keeps_future_values_and_rejects_invalid_filters(_app: Application) {
    let mut page = common::json("voucherlist-list");
    page["content"][0]["voucherType"] = json!("futuretype");
    page["content"][0]["voucherStatus"] = json!("futurestatus");
    let fake = fake(client::sequence().push(client::response().json(page)));
    let sdk = Client::resolve().await.unwrap();
    for filters in [
        VoucherlistFilters {
            statuses: vec![VoucherStatus::Overdue, VoucherStatus::Open],
            ..Default::default()
        },
        VoucherlistFilters {
            contact_id: Some("invalid".into()),
            ..Default::default()
        },
    ] {
        assert_invalid(sdk.voucherlist().list(filters).map(drop));
    }
    fake.assert_nothing_sent();

    let overdue = sdk
        .voucherlist()
        .list(VoucherlistFilters {
            statuses: vec![VoucherStatus::Overdue],
            ..Default::default()
        })
        .unwrap();
    let entries: Vec<_> = overdue.stream().try_collect().await.unwrap();
    assert_eq!(entries[0].voucher_type, "futuretype");
    assert_eq!(entries[0].voucher_status, "futurestatus");
}

#[laravel::test(app = common::create)]
async fn updates_a_voucher_only_with_a_version_and_its_file_list(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(response("vouchers-create-response", 200))
            .push(response("vouchers-create-response", 200)),
    );
    let sdk = Client::resolve().await.unwrap();
    let voucher = |version, files| {
        let mut voucher = Voucher::new(VoucherType::SalesInvoice, TaxType::Gross);
        voucher.voucher_status = Some(VoucherStatus::Open);
        voucher.version = version;
        voucher.files = files;
        voucher
    };
    for (version, files) in [
        (None, Some(Vec::new())),
        (Some(-1), Some(Vec::new())),
        (Some(1), None),
    ] {
        assert_invalid(sdk.vouchers().update(ID, &voucher(version, files)).await);
    }
    assert_invalid(sdk.vouchers().create(&voucher(Some(0), None)).await);
    fake.assert_nothing_sent();

    let minimal = voucher(Some(1), Some(Vec::new()));
    sdk.vouchers().update(ID, &minimal).await.unwrap();
    let read: Voucher = record("vouchers-get");
    assert_eq!(read.total_tax_amount.as_ref().unwrap().as_str(), "19.00");
    sdk.vouchers().update(ID, &read).await.unwrap();

    let requests = fake.sent();
    for request in &requests {
        assert_request(request, Method::PUT, &format!("vouchers/{ID}"));
    }
    assert_eq!(
        requests[0].json::<Value>().unwrap(),
        json!({
            "type": "salesinvoice", "taxType": "gross", "version": 1,
            "voucherStatus": "open", "files": [],
        })
    );
    let body = std::str::from_utf8(requests[1].body()).unwrap();
    assert!(body.contains(r#""totalTaxAmount":19.00"#));
    let body: Value = requests[1].json().unwrap();
    for field in ["id", "organizationId", "createdDate", "updatedDate"] {
        assert!(body.get(field).is_none(), "{field}");
    }
}

#[laravel::test(app = common::create)]
async fn assigns_an_uploaded_file_to_a_voucher_without_the_type_part(_app: Application) {
    let fake =
        fake(client::sequence().push(client::response().status(202).json(json!({ "id": ID }))));
    let sdk = Client::resolve().await.unwrap();
    let file = sdk
        .vouchers()
        .upload_file(ID, "/tmp/receipt.xml", b"<x/>")
        .await
        .unwrap();
    assert_eq!(file.id, ID);
    let request = &fake.sent()[0];
    assert_request(request, Method::POST, &format!("vouchers/{ID}/files"));
    let body = std::str::from_utf8(request.body()).unwrap();
    assert!(body.contains(r#"filename="receipt.xml""#));
    assert!(body.contains("Content-Type: application/xml\r\n\r\n<x/>\r\n--"));
    assert!(body.ends_with("--\r\n"));
    assert!(!body.contains(r#"name="type""#));
}
