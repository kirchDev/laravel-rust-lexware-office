mod common;

use futures_util::{StreamExt, TryStreamExt};
use laravel::http::{Method, client};
use laravel::testing::prelude::*;
use laravel_lexware_office::{
    Client, LexwareOfficeException as Error,
    data::{Article, Contact, CreditNote, Invoice, Quotation, Record, SubscriptionInput},
    enums::{ArticleType, EventType, MediaType},
    resources::{ArticleFilters, ContactFilters},
};
use serde_json::{Value, json};

use common::{BASE, ID, fake, fixture, response};

fn record<T: Record>(fixture_name: &str) -> T {
    T::from_json(fixture(&format!("{fixture_name}.json"))).unwrap()
}

fn assert_request(request: &client::Request, method: Method, path: &str, accept: &str) {
    assert_eq!(request.method(), method);
    assert_eq!(request.url(), format!("{BASE}/{path}"));
    assert_eq!(
        request.header("authorization"),
        Some("Bearer fixture-token")
    );
    assert_eq!(request.header("accept"), Some(accept));
}

#[laravel::test(app = common::create)]
async fn gets_each_record_and_resolves_the_same_client(app: Application) {
    let reads = [
        "contacts",
        "articles",
        "invoices",
        "quotations",
        "credit-notes",
        "event-subscriptions",
    ];
    let fake = fake(reads.iter().fold(client::sequence(), |seq, path| {
        seq.push(response(&format!("{path}-get"), 200))
    }));
    let client = Client::resolve().await.unwrap();
    let injected = app.resolve::<Client>().await;
    assert!(std::ptr::eq(&*client, &*injected));

    let actual = [
        client.contacts().get(ID).await.unwrap().id.unwrap(),
        client.articles().get(ID).await.unwrap().id.unwrap(),
        client.invoices().get(ID).await.unwrap().id.unwrap(),
        client.quotations().get(ID).await.unwrap().id.unwrap(),
        client.credit_notes().get(ID).await.unwrap().id.unwrap(),
        client
            .event_subscriptions()
            .get(ID)
            .await
            .unwrap()
            .subscription_id,
    ];
    fake.assert_sent_count(6);
    for ((path, actual_id), request) in reads.into_iter().zip(actual).zip(fake.sent()) {
        let expected = common::json(&format!("{path}-get"));
        let field = if path == "event-subscriptions" {
            "subscriptionId"
        } else {
            "id"
        };
        assert_eq!(expected[field], actual_id);
        assert_request(
            &request,
            Method::GET,
            &format!("{path}/{ID}"),
            "application/json",
        );
    }
}

#[laravel::test(app = common::create)]
async fn creates_each_resource_with_writable_fields(_app: Application) {
    let paths = [
        "contacts",
        "articles",
        "invoices",
        "quotations",
        "credit-notes",
        "event-subscriptions",
    ];
    let fake = fake(paths.iter().fold(client::sequence(), |seq, path| {
        seq.push(response(&format!("{path}-create-response"), 201))
    }));
    let client = Client::resolve().await.unwrap();
    let created = [
        client
            .contacts()
            .create(&record("contacts-create-request"))
            .await
            .unwrap(),
        client
            .articles()
            .create(&record("articles-create-request"))
            .await
            .unwrap(),
        client
            .invoices()
            .create(&record("invoices-create-request"), false, None)
            .await
            .unwrap(),
        client
            .quotations()
            .create(&record("quotations-create-request"), false)
            .await
            .unwrap(),
        client
            .credit_notes()
            .create(&record("credit-notes-create-request"), false, None)
            .await
            .unwrap(),
        client
            .event_subscriptions()
            .create(&record("event-subscriptions-create-request"))
            .await
            .unwrap(),
    ];

    fake.assert_sent_count(6);
    for ((path, result), request) in paths.into_iter().zip(created).zip(fake.sent()) {
        assert_request(&request, Method::POST, path, "application/json");
        assert_eq!(request.header("content-type"), Some("application/json"));
        let actual: Value = request.json().unwrap();
        let mut expected = common::json(&format!("{path}-create-request"));
        let fields = expected.as_object_mut().unwrap();
        fields.remove("archived");
        fields.remove("organizationId");
        if path == "quotations" {
            fields.remove("version");
            fields.remove("taxAmounts");
            let price = fields["totalPrice"].as_object().unwrap();
            let mut price = price.clone();
            for key in ["totalNetAmount", "totalGrossAmount", "totalTaxAmount"] {
                price.remove(key);
            }
            fields.insert("totalPrice".into(), Value::Object(price));
            remove_line_amounts(fields.get_mut("lineItems").unwrap());
        }
        assert_eq!(actual, expected, "{path}");
        assert_eq!(
            serde_json::to_value(result).unwrap(),
            common::json(&format!("{path}-create-response"))
        );
    }
}

fn remove_line_amounts(items: &mut Value) {
    for item in items.as_array_mut().unwrap() {
        let item = item.as_object_mut().unwrap();
        item.remove("lineItemAmount");
        if let Some(sub_items) = item.get_mut("subItems") {
            remove_line_amounts(sub_items);
        }
    }
}

#[laravel::test(app = common::create)]
async fn updates_with_versions_and_deletes_articles_and_subscriptions(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(response("contacts-create-response", 200))
            .push(response("articles-update-response", 200))
            .push(client::response().status(204))
            .push(client::response().status(204)),
    );
    let client = Client::resolve().await.unwrap();
    let data: Contact = record("contacts-company");
    assert_eq!(data.roles.customer.as_ref().unwrap().number, Some(10307));
    let contact = client.contacts().update(ID, &data).await.unwrap();
    let article = client
        .articles()
        .update(ID, &record("articles-update-request"))
        .await
        .unwrap();
    client.articles().delete(ID).await.unwrap();
    client.event_subscriptions().delete(ID).await.unwrap();
    assert_eq!(contact.id, common::json("contacts-create-response")["id"]);
    assert_eq!(article.id, common::json("articles-update-response")["id"]);

    fake.assert_sent_count(4);
    let requests = fake.sent();
    let contact: Value = requests[0].json().unwrap();
    let original = common::json("contacts-company");
    assert_eq!(contact["roles"], json!({"customer": {}, "vendor": {}}));
    assert_eq!(contact["version"], 1);
    for field in ["company", "addresses", "phoneNumbers"] {
        assert_eq!(contact[field], original[field]);
    }
    assert!(contact.get("id").is_none());
    assert_eq!(
        requests[1].json::<Value>().unwrap(),
        common::json("articles-update-request")
    );
    assert!(
        std::str::from_utf8(requests[1].body())
            .unwrap()
            .contains("\"netPrice\":61.90")
    );
    for (request, (method, group)) in requests.iter().zip([
        (Method::PUT, "contacts"),
        (Method::PUT, "articles"),
        (Method::DELETE, "articles"),
        (Method::DELETE, "event-subscriptions"),
    ]) {
        assert_request(
            request,
            method,
            &format!("{group}/{ID}"),
            "application/json",
        );
    }
}

#[laravel::test(app = common::create)]
async fn finalizes_sales_vouchers_and_renders_and_downloads_each(_app: Application) {
    let paths = ["invoices", "quotations", "credit-notes"];
    let bytes = b"%PDF-\x00\xff";
    let fake = fake(paths.iter().fold(client::sequence(), |seq, path| {
        seq.push(response(&format!("{path}-create-response"), 201))
            .push(response(&format!("{path}-document"), 200))
            .push(
                client::response()
                    .body(&bytes[..])
                    .header("Content-Type", "application/pdf")
                    .header("Content-Disposition", "inline; filename=\"voucher.pdf\""),
            )
    }));
    let client = Client::resolve().await.unwrap();

    let invoices = client.invoices();
    let invoice: Invoice = record("invoices-create-request");
    invoices.create(&invoice, true, Some(ID)).await.unwrap();
    let invoice_document = invoices.render_document(ID).await.unwrap();
    let invoice_file = invoices.download(ID, MediaType::Pdf).await.unwrap();

    let quotations = client.quotations();
    let quotation: Quotation = record("quotations-create-request");
    quotations.create(&quotation, true).await.unwrap();
    let quotation_document = quotations.render_document(ID).await.unwrap();
    let quotation_file = quotations.download(ID, MediaType::Pdf).await.unwrap();

    let credit_notes = client.credit_notes();
    let credit_note: CreditNote = record("credit-notes-create-request");
    credit_notes
        .create(&credit_note, true, Some(ID))
        .await
        .unwrap();
    let credit_note_document = credit_notes.render_document(ID).await.unwrap();
    let credit_note_file = credit_notes.download(ID, MediaType::Pdf).await.unwrap();

    fake.assert_sent_count(9);
    for (index, ((path, document), file)) in paths
        .into_iter()
        .zip([invoice_document, quotation_document, credit_note_document])
        .zip([invoice_file, quotation_file, credit_note_file])
        .enumerate()
    {
        let requests = fake.sent();
        let write_path = if path == "quotations" {
            format!("{path}?finalize=true")
        } else {
            format!("{path}?finalize=true&precedingSalesVoucherId={ID}")
        };
        assert_request(
            &requests[index * 3],
            Method::POST,
            &write_path,
            "application/json",
        );
        assert_request(
            &requests[index * 3 + 1],
            Method::GET,
            &format!("{path}/{ID}/document"),
            "application/json",
        );
        assert_request(
            &requests[index * 3 + 2],
            Method::GET,
            &format!("{path}/{ID}/file"),
            "application/pdf",
        );
        assert_eq!(
            document.document_file_id,
            common::json(&format!("{path}-document"))["documentFileId"]
        );
        assert_eq!(file.contents, bytes);
        assert_eq!(file.content_type, "application/pdf");
        assert_eq!(file.content_disposition, "inline; filename=\"voucher.pdf\"");
    }
}

#[laravel::test(app = common::create)]
async fn uploads_replay_identical_multipart_bytes_and_files_download_binary(_app: Application) {
    let bytes = b"%PDF-\x00\xff";
    let fake = fake(
        client::sequence()
            .push(client::response().status(429))
            .push(response("files-upload", 202))
            .push(
                client::response()
                    .header("Content-Type", "")
                    .body(&bytes[..]),
            ),
    );
    let client = Client::resolve().await.unwrap();
    let uploaded = client.files().upload("example.pdf", bytes).await.unwrap();
    assert_eq!(
        serde_json::to_value(uploaded).unwrap(),
        common::json("files-upload")
    );
    let file = client
        .files()
        .download(ID, MediaType::default())
        .await
        .unwrap();
    assert_eq!(file.contents, bytes);
    assert_eq!(file.content_type, "");
    assert_eq!(file.content_disposition, "");

    fake.assert_sent_count(3);
    let requests = fake.sent();
    let content_type = requests[0].header("content-type").unwrap();
    let boundary = content_type
        .strip_prefix("multipart/form-data; boundary=")
        .unwrap();
    let body = requests[0].body();
    assert!(body.starts_with(format!("--{boundary}\r\n").as_bytes()));
    assert!(body.ends_with(format!("--{boundary}--\r\n").as_bytes()));
    for part in [
        b"name=\"file\"; filename=\"example.pdf\"".as_slice(),
        b"name=\"type\"\r\n\r\nvoucher",
        bytes,
    ] {
        assert!(body.windows(part.len()).any(|window| window == part));
    }
    assert_eq!(requests[1].body(), body);
    assert_eq!(requests[1].header("content-type"), Some(content_type));
    for request in &requests[..2] {
        assert_request(request, Method::POST, "files", "application/json");
    }
    assert_request(&requests[2], Method::GET, &format!("files/{ID}"), "*/*");
}

#[laravel::test(app = common::create)]
async fn restarts_paginated_queries_and_keeps_each_filter(_app: Application) {
    let mut articles0 = common::json("articles-list");
    articles0["last"] = json!(false);
    let mut articles1 = common::json("articles-list");
    articles1["number"] = json!(1);
    let mut contacts0 = common::json("contacts-list");
    contacts0["last"] = json!(false);
    let mut contacts1 = common::json("contacts-list");
    contacts1["number"] = json!(1);
    let fake = fake(
        client::sequence()
            .push(client::response().json(&contacts0))
            .push(client::response().json(&contacts0))
            .push(client::response().json(&contacts1))
            .push(client::response().json(&articles0))
            .push(client::response().json(&articles1)),
    );

    let client = Client::resolve().await.unwrap();
    let contacts = client
        .contacts()
        .list(ContactFilters {
            name: Some("johnson & partner <Ä> &amp; &lt;x&gt; &amp".into()),
            email: Some("a+b&c@example.com".into()),
            number: Some(0),
            customer: Some(false),
            vendor: Some(true),
            size: 2,
        })
        .unwrap();
    let articles = client
        .articles()
        .list(ArticleFilters {
            article_number: Some("X & Y".into()),
            gtin: Some("".into()),
            r#type: Some(ArticleType::Product),
            ..Default::default()
        })
        .unwrap();
    fake.assert_nothing_sent();
    {
        let stream = contacts.stream();
        futures_util::pin_mut!(stream);
        let first = stream.try_next().await.unwrap().unwrap();
        assert_eq!(first.id.unwrap(), contacts0["content"][0]["id"]);
        fake.assert_sent_count(1);
    }

    let results: Vec<_> = contacts.stream().try_collect().await.unwrap();
    let ids = results
        .iter()
        .map(|contact| contact.id.as_deref().unwrap())
        .collect::<Vec<_>>();
    let ordered_ids: Vec<_> = contacts0["content"]
        .as_array()
        .unwrap()
        .iter()
        .chain(contacts1["content"].as_array().unwrap())
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ordered_ids);
    fake.assert_sent_count(3);
    let articles: Vec<_> = articles.stream().try_collect().await.unwrap();
    assert_eq!(articles.len(), 4);
    fake.assert_sent_count(5);

    for (index, request) in fake.sent().iter().enumerate() {
        let url = url::Url::parse(request.url()).unwrap();
        let params: Vec<_> = url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect();
        let expected = if index < 3 {
            assert_eq!(url.path(), "/v1/contacts");
            vec![
                (
                    "name",
                    "johnson &amp; partner &lt;Ä&gt; &amp; &lt;x&gt; &amp;amp",
                ),
                ("email", "a+b&amp;c@example.com"),
                ("number", "0"),
                ("customer", "false"),
                ("vendor", "true"),
                ("page", if index == 2 { "1" } else { "0" }),
                ("size", "2"),
            ]
        } else {
            assert_eq!(url.path(), "/v1/articles");
            vec![
                ("articleNumber", "X & Y"),
                ("gtin", ""),
                ("type", "PRODUCT"),
                ("page", if index == 4 { "1" } else { "0" }),
                ("size", "25"),
            ]
        };
        assert_eq!(
            params,
            expected
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value.to_owned()))
                .collect::<Vec<_>>()
        );
    }
}

#[laravel::test(app = common::create)]
async fn rejects_unexpected_page_numbers_before_yielding_and_stops_on_bad_items(_app: Application) {
    let mut wrong = common::json("contacts-list");
    wrong["number"] = json!(1);
    let mut malformed = common::json("articles-list");
    malformed["content"][1] = json!([]);
    let fake = fake(
        client::sequence()
            .push(client::response().json(wrong))
            .push(client::response().json(malformed)),
    );
    let client = Client::resolve().await.unwrap();
    let contacts = client.contacts().list(ContactFilters::default()).unwrap();
    let articles = client.articles().list(ArticleFilters::default()).unwrap();

    let first = contacts.stream();
    futures_util::pin_mut!(first);
    assert!(matches!(
        first.next().await,
        Some(Err(Error::MalformedResponse { status: 200, .. }))
    ));
    assert!(first.next().await.is_none());
    let second = articles.stream();
    futures_util::pin_mut!(second);
    assert!(second.try_next().await.unwrap().is_some());
    assert!(matches!(
        second.try_next().await,
        Err(Error::MalformedResponse { status: 200, .. })
    ));
    assert!(second.next().await.is_none());
    fake.assert_sent_count(2);
}

#[laravel::test(app = common::create)]
async fn lists_and_replaces_subscriptions_and_reports_partial_failure(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(response("event-subscriptions-list", 200))
            .push(client::response().status(204))
            .push(response("event-subscriptions-create-response", 201))
            .push(client::response().status(404))
            .push(client::response().status(204))
            .push(response("error-codes-regular-error-response", 406)),
    );
    let client = Client::resolve().await.unwrap();
    let subscriptions = client.event_subscriptions();
    let list = subscriptions.list().await.unwrap();
    assert_eq!(
        list[0].subscription_id,
        common::json("event-subscriptions-get")["subscriptionId"]
    );
    let input = record("event-subscriptions-create-request");
    let id = subscriptions.update(ID, &input).await.unwrap().id;
    assert_eq!(
        id,
        common::json("event-subscriptions-create-response")["id"]
    );
    assert!(matches!(
        subscriptions.update(ID, &input).await,
        Err(Error::NotFound(_))
    ));
    assert!(matches!(
        subscriptions.update(ID, &input).await,
        Err(Error::SubscriptionReplacementFailed { deleted_id, source })
            if deleted_id == ID && matches!(*source, Error::Validation(_))
                && source.error()["traceId"] == "90d78d0777be"
    ));

    fake.assert_sent_count(6);
    for (request, (method, suffix)) in fake.sent().iter().zip([
        (Method::GET, "event-subscriptions".to_owned()),
        (Method::DELETE, format!("event-subscriptions/{ID}")),
        (Method::POST, "event-subscriptions".to_owned()),
        (Method::DELETE, format!("event-subscriptions/{ID}")),
        (Method::DELETE, format!("event-subscriptions/{ID}")),
        (Method::POST, "event-subscriptions".to_owned()),
    ]) {
        assert_request(request, method, &suffix, "application/json");
    }
}

#[laravel::test(app = common::create)]
async fn rejects_caller_errors_before_touching_http(_app: Application) {
    let fake = client::fake().prevent_stray_requests();
    let client = Client::resolve().await.unwrap();
    let contact: Contact = record("contacts-company");
    let article: Article = record("articles-create-request");
    assert!(matches!(
        client.contacts().get("bad").await,
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        client.contacts().create(&contact).await,
        Err(Error::InvalidArgument(_))
    ));
    let mut invalid = contact;
    invalid.version = -1;
    assert!(matches!(
        client.contacts().update(ID, &invalid).await,
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        client.articles().update(ID, &article).await,
        Err(Error::InvalidArgument(_))
    ));
    let mut invalid = article;
    invalid.version = Some(2);
    assert!(matches!(
        client.articles().create(&invalid).await,
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        client.contacts().list(ContactFilters {
            size: 0,
            ..Default::default()
        }),
        Err(Error::InvalidArgument(_))
    ));
    assert!(matches!(
        client.articles().list(ArticleFilters {
            size: 251,
            ..Default::default()
        }),
        Err(Error::InvalidArgument(_))
    ));
    for callback in ["http://example.test", "https:///example.test", "https://"] {
        assert!(SubscriptionInput::new(EventType::ContactCreated, callback).is_err());
        let invalid = SubscriptionInput {
            event_type: EventType::ContactCreated,
            callback_url: callback.into(),
        };
        assert!(matches!(
            client.event_subscriptions().update(ID, &invalid).await,
            Err(Error::InvalidArgument(_))
        ));
    }
    fake.assert_nothing_sent();
}

#[test]
fn decimal_records_preserve_full_lexemes_and_optional_empty_values() {
    use laravel_lexware_office::data::Decimal;

    for value in [
        "61.90",
        "-0",
        "99999999999999999999999999999",
        "2.00E+10000",
        "-0.001e-02",
    ] {
        let number = Decimal::new(value).unwrap();
        assert_eq!(serde_json::to_string(&number).unwrap(), value);
        assert_eq!(
            serde_json::from_str::<Decimal>(value).unwrap().as_str(),
            value
        );
        let body = format!(r#"{{"currency":"EUR","netAmount":{value}}}"#);
        let price = laravel_lexware_office::data::UnitPrice::from_json(&body).unwrap();
        assert_eq!(price.net_amount.unwrap().as_str(), value);
    }
    for value in ["NaN", "+2", "07", "2.", " 0", "false", "1\n", "\"61.90\""] {
        assert!(Decimal::new(value).is_err(), "{value}");
    }
    assert!(serde_json::from_str::<Decimal>(r#""61.90""#).is_err());
    assert!(
        laravel_lexware_office::data::UnitPrice::from_json(
            r#"{"currency":"EUR","netAmount":"61.90"}"#
        )
        .is_err()
    );
    assert!(laravel_lexware_office::data::Person::from_json(r#"{"lastName":3.15}"#).is_err());
    let person = laravel_lexware_office::data::Person::from_json(r#"{"lastName":"3.15"}"#).unwrap();
    assert_eq!(person.last_name, "3.15");

    let contact = Contact::from_json(
        r#"{
        "roles":{"customer":{"number":98}}, "version":0, "note":"",
        "company":{"name":"","allowTaxFreeInvoices":false,"contactPersons":[]},
        "emailAddresses":{"business":[]},"archived":false,"unknown":true
    }"#,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_value(contact).unwrap(),
        json!({
            "roles":{"customer":{}}, "version":0, "note":"",
            "company":{"name":"","allowTaxFreeInvoices":false,"contactPersons":[]},
            "emailAddresses":{"business":[]}
        })
    );
    assert!(Contact::from_json(r#"{"roles":{"customer":[]},"version":0}"#).is_err());
    assert!(Contact::from_json(r#"{"roles":{}}"#).is_err());
}

#[laravel::test(app = common::create)]
async fn empty_final_pages_end_but_empty_nonterminal_pages_fail_immediately(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(
                client::response()
                    .status(202)
                    .json(json!({"number":0,"last":false,"content":[]})),
            )
            .push(
                client::response()
                    .status(203)
                    .json(json!({"number":0,"last":true,"content":[]})),
            ),
    );
    let sdk = Client::resolve().await.unwrap();
    let contacts = sdk.contacts().list(ContactFilters::default()).unwrap();
    let first = contacts.stream();
    futures_util::pin_mut!(first);
    assert!(matches!(
        first.try_next().await,
        Err(Error::MalformedResponse { status: 202, .. })
    ));
    assert!(first.next().await.is_none());
    fake.assert_sent_count(1);

    let articles = sdk.articles().list(ArticleFilters::default()).unwrap();
    let last = articles.stream();
    futures_util::pin_mut!(last);
    assert!(last.try_next().await.unwrap().is_none());
    fake.assert_sent_count(2);
}

#[laravel::test(app = common::create)]
async fn preceding_voucher_ids_are_validated_and_empty_ids_are_omitted(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(response("invoices-create-response", 201))
            .push(response("credit-notes-create-response", 201)),
    );
    let sdk = Client::resolve().await.unwrap();
    let invoice = record("invoices-create-request");
    let credit_note = record("credit-notes-create-request");

    for invalid in ["bogus", " ", "e9066f048cc7461693f8ac9ecc8479c8"] {
        assert!(matches!(
            sdk.invoices().create(&invoice, false, Some(invalid)).await,
            Err(Error::InvalidArgument(_))
        ));
        assert!(matches!(
            sdk.credit_notes()
                .create(&credit_note, false, Some(invalid))
                .await,
            Err(Error::InvalidArgument(_))
        ));
    }
    fake.assert_nothing_sent();
    sdk.invoices()
        .create(&invoice, false, Some(""))
        .await
        .unwrap();
    sdk.credit_notes()
        .create(&credit_note, false, Some(""))
        .await
        .unwrap();
    let requests = fake.sent();
    assert_request(&requests[0], Method::POST, "invoices", "application/json");
    assert_request(
        &requests[1],
        Method::POST,
        "credit-notes",
        "application/json",
    );
    fake.assert_sent_count(2);
}

#[laravel::test(app = common::create)]
async fn rejects_unsupported_line_items_but_preserves_supported_discounts_and_quotation_options(
    _app: Application,
) {
    let fake = fake(
        client::sequence()
            .push(response("invoices-create-response", 201))
            .push(response("credit-notes-create-response", 201))
            .push(response("quotations-create-response", 201)),
    );
    let sdk = Client::resolve().await.unwrap();

    let mut invoice: Invoice = record("invoices-create-request");
    let mut credit: CreditNote = record("credit-notes-create-request");
    let mut quotation: Quotation = record("quotations-create-request");
    for (field, value) in [
        ("optional", json!(false)),
        ("alternative", json!(false)),
        ("subItems", json!([])),
    ] {
        let mut bad_invoice = common::json("invoices-create-request");
        bad_invoice["lineItems"][0][field] = value.clone();
        let bad_invoice = Invoice::from_json(bad_invoice.to_string()).unwrap();
        assert!(matches!(
            sdk.invoices().create(&bad_invoice, false, None).await,
            Err(Error::InvalidArgument(_))
        ));

        let mut bad_credit = common::json("credit-notes-create-request");
        bad_credit["lineItems"][0][field] = value;
        let bad_credit = CreditNote::from_json(bad_credit.to_string()).unwrap();
        assert!(matches!(
            sdk.credit_notes().create(&bad_credit, false, None).await,
            Err(Error::InvalidArgument(_))
        ));
    }
    let zero = laravel_lexware_office::data::Decimal::new("0").unwrap();
    credit.line_items[0].discount_percentage = Some(zero.clone());
    assert!(matches!(
        sdk.credit_notes().create(&credit, false, None).await,
        Err(Error::InvalidArgument(_))
    ));
    fake.assert_nothing_sent();

    invoice.line_items[0].discount_percentage = Some(zero.clone());
    sdk.invoices().create(&invoice, false, None).await.unwrap();
    credit.line_items[0].discount_percentage = None;
    credit.total_price.total_discount_percentage = Some(zero);
    sdk.credit_notes()
        .create(&credit, false, None)
        .await
        .unwrap();
    quotation.line_items[0].alternative = Some(false);
    quotation.line_items[0].optional = Some(false);
    quotation.line_items[0].sub_items = Some(Vec::new());
    sdk.quotations().create(&quotation, false).await.unwrap();

    let sent = fake.sent();
    assert_eq!(
        sent[0].json::<Value>().unwrap()["lineItems"][0]["discountPercentage"],
        0
    );
    assert_eq!(
        sent[1].json::<Value>().unwrap()["totalPrice"]["totalDiscountPercentage"],
        0
    );
    let body = sent[2].json::<Value>().unwrap();
    assert_eq!(body["lineItems"][0]["optional"], false);
    assert_eq!(body["lineItems"][0]["alternative"], false);
    assert_eq!(body["lineItems"][0]["subItems"], json!([]));
}

#[laravel::test(app = common::create)]
async fn unusable_callback_ports_are_rejected_before_deleting_a_subscription(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(client::response().status(204))
            .push(response("error-codes-regular-error-response", 406)),
    );
    let sdk = Client::resolve().await.unwrap();

    for callback in [
        "https://example.test:0/callback",
        "https://example.test:/callback",
        "https://example.test:65536/callback",
        "https://[::1]:/callback",
        "https://[::1]:00/callback",
    ] {
        let input = SubscriptionInput {
            event_type: EventType::ContactCreated,
            callback_url: callback.into(),
        };
        assert!(
            matches!(
                sdk.event_subscriptions().update(ID, &input).await,
                Err(Error::InvalidArgument(_))
            ),
            "{callback}"
        );
        assert!(SubscriptionInput::new(EventType::ContactCreated, callback).is_err());
    }
    fake.assert_nothing_sent();
    for callback in [
        "https://example.test:443/callback",
        "https://[::1]/callback",
        "https://[::1]:65535/callback",
    ] {
        assert!(SubscriptionInput::new(EventType::ContactCreated, callback).is_ok());
    }
}

#[laravel::test(app = common::create)]
async fn uploads_send_only_the_basename_and_choose_the_file_part_media_type(_app: Application) {
    let inputs = [
        ("reports/Quarter.PDF", "Quarter.PDF", "application/pdf"),
        (r"reports\receipt.jpg", "receipt.jpg", "image/jpeg"),
        ("reports/receipt.jpeg", "receipt.jpeg", "image/jpeg"),
        (r"reports\image.png", "image.png", "image/png"),
        ("reports/data.XML", "data.XML", "application/xml"),
        (
            "reports/voucher.txt",
            "voucher.txt",
            "application/octet-stream",
        ),
        ("reports/voucher", "voucher", "application/octet-stream"),
    ];
    let fake = fake(inputs.iter().fold(client::sequence(), |seq, _| {
        seq.push(response("files-upload", 202))
    }));
    let sdk = Client::resolve().await.unwrap();
    for (filename, _, _) in inputs {
        sdk.files().upload(filename, b"example").await.unwrap();
    }
    for ((_, basename, media_type), request) in inputs.into_iter().zip(fake.sent()) {
        let body = std::str::from_utf8(request.body()).unwrap();
        assert!(body.contains(&format!("name=\"file\"; filename=\"{basename}\"\r\n")));
        assert!(
            body.to_ascii_lowercase()
                .contains(&format!("content-type: {media_type}\r\n\r\nexample"))
        );
        assert!(!body.contains("reports"));
    }
    fake.assert_sent_count(inputs.len());
}
