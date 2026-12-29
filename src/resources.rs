//! Typed endpoint groups and lazy pagination.

use std::marker::PhantomData;

use futures_core::Stream;
use laravel::http::Method;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::data::*;
use crate::enums::{ArticleType, MediaType};
use crate::transport::{Query, Transport, malformed};
use crate::{LexwareOfficeException as Error, Result};

fn validate_uuid(id: &str) -> Result<()> {
    if id.len() != 36 || uuid::Uuid::try_parse(id).is_err() {
        return Err(Error::InvalidArgument("Expected a resource UUID."));
    }
    Ok(())
}

fn path(group: &str, id: &str) -> Result<String> {
    validate_uuid(id)?;
    Ok(format!("{group}/{id}"))
}

fn filter(query: &mut Query, key: &'static str, value: Option<impl ToString>) {
    if let Some(value) = value {
        query.push((key, value.to_string()));
    }
}

/// Encode text for the filters that Lexware compares with HTML-encoded data. Existing entities
/// stay as they are.
fn search_text(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for (index, character) in value.char_indices() {
        match character {
            '&' if !["&amp;", "&lt;", "&gt;"]
                .iter()
                .any(|entity| value[index..].starts_with(entity)) =>
            {
                encoded.push_str("&amp;");
            }
            '<' => encoded.push_str("&lt;"),
            '>' => encoded.push_str("&gt;"),
            other => encoded.push(other),
        }
    }
    encoded
}

/// Filters for a fresh contacts query. The default page size is 25.
#[derive(Clone, Debug)]
pub struct ContactFilters {
    pub name: Option<String>,
    pub email: Option<String>,
    pub number: Option<i64>,
    pub customer: Option<bool>,
    pub vendor: Option<bool>,
    pub size: u16,
}

impl Default for ContactFilters {
    fn default() -> Self {
        Self {
            name: None,
            email: None,
            number: None,
            customer: None,
            vendor: None,
            size: 25,
        }
    }
}

/// Filters for a fresh articles query. The default page size is 25.
#[derive(Clone, Debug)]
pub struct ArticleFilters {
    pub article_number: Option<String>,
    pub gtin: Option<String>,
    pub r#type: Option<ArticleType>,
    pub size: u16,
}

impl Default for ArticleFilters {
    fn default() -> Self {
        Self {
            article_number: None,
            gtin: None,
            r#type: None,
            size: 25,
        }
    }
}

pub struct Contacts<'a>(pub(crate) &'a Transport);

impl Contacts<'_> {
    const PATH: &str = "contacts";

    pub async fn get(&self, id: &str) -> Result<Contact> {
        self.0.get(&path(Self::PATH, id)?, &Query::new()).await
    }

    pub async fn create(&self, contact: &Contact) -> Result<ActionResult> {
        if contact.version != 0 {
            return Err(Error::InvalidArgument("A new contact starts at version 0."));
        }

        self.0
            .write(Method::POST, Self::PATH, &Query::new(), contact)
            .await
    }

    pub async fn update(&self, id: &str, contact: &Contact) -> Result<ActionResult> {
        if contact.version < 0 {
            return Err(Error::InvalidArgument(
                "Supply the version from the latest read.",
            ));
        }

        self.0
            .write(Method::PUT, &path(Self::PATH, id)?, &Query::new(), contact)
            .await
    }

    pub fn list(&self, filters: ContactFilters) -> Result<Pages<Contact>> {
        let mut query = Query::new();
        filter(&mut query, "name", filters.name.as_deref().map(search_text));
        filter(
            &mut query,
            "email",
            filters.email.as_deref().map(search_text),
        );
        filter(&mut query, "number", filters.number);
        filter(&mut query, "customer", filters.customer);
        filter(&mut query, "vendor", filters.vendor);
        Pages::new(self.0, Self::PATH, query, filters.size)
    }
}

pub struct Articles<'a>(pub(crate) &'a Transport);

impl Articles<'_> {
    const PATH: &str = "articles";

    pub async fn get(&self, id: &str) -> Result<Article> {
        self.0.get(&path(Self::PATH, id)?, &Query::new()).await
    }

    pub async fn create(&self, article: &Article) -> Result<ActionResult> {
        if article.version.unwrap_or_default() != 0 {
            return Err(Error::InvalidArgument("A new article starts at version 0."));
        }

        self.0
            .write(Method::POST, Self::PATH, &Query::new(), article)
            .await
    }

    pub async fn update(&self, id: &str, article: &Article) -> Result<ActionResult> {
        if !article.version.is_some_and(|version| version >= 0) {
            return Err(Error::InvalidArgument(
                "Supply the version from the latest read.",
            ));
        }

        self.0
            .write(Method::PUT, &path(Self::PATH, id)?, &Query::new(), article)
            .await
    }

    pub async fn delete(&self, id: &str) -> Result<()> {
        self.0.delete(&path(Self::PATH, id)?).await
    }

    pub fn list(&self, filters: ArticleFilters) -> Result<Pages<Article>> {
        let mut query = Query::new();
        filter(&mut query, "articleNumber", filters.article_number);
        filter(&mut query, "gtin", filters.gtin);
        filter(&mut query, "type", filters.r#type.map(ArticleType::as_str));
        Pages::new(self.0, Self::PATH, query, filters.size)
    }
}

/// A reusable query. Each stream starts on page 0 and fetches only on demand.
pub struct Pages<T> {
    transport: Transport,
    path: &'static str,
    query: Query,
    size: u16,
    record: PhantomData<fn() -> T>,
}

impl<T: Record> Pages<T> {
    fn new(transport: &Transport, path: &'static str, query: Query, size: u16) -> Result<Self> {
        if !(1..=250).contains(&size) {
            return Err(Error::InvalidArgument(
                "Page size must be between 1 and 250.",
            ));
        }

        Ok(Self {
            transport: transport.clone(),
            path,
            query,
            size,
            record: PhantomData,
        })
    }

    pub fn stream(&self) -> impl Stream<Item = Result<T>> + use<'_, T> {
        async_stream::try_stream! {
            for number in 0_u64.. {
                let mut query = self.query.clone();
                query.push(("page", number.to_string()));
                query.push(("size", self.size.to_string()));
                let (status, page): (_, Page) = self.transport.get_with_status(self.path, &query).await?;
                if page.number != number {
                    Err(malformed(status, serde::de::Error::custom("Unexpected page number.")))?;
                }
                if page.content.is_empty() && !page.last {
                    Err(malformed(status, serde::de::Error::custom("Empty nonterminal page.")))?;
                }
                for raw in page.content {
                    yield decode_object(&raw).map_err(|source| malformed(status, source))?;
                }
                if page.last {
                    break;
                }
            }
        }
    }
}

#[derive(Deserialize)]
struct Page {
    number: u64,
    last: bool,
    content: Vec<Box<RawValue>>,
}

impl Record for Page {}

pub type Invoices<'a> = SalesVouchers<'a, Invoice>;
pub type Quotations<'a> = SalesVouchers<'a, Quotation>;
pub type CreditNotes<'a> = SalesVouchers<'a, CreditNote>;

pub struct SalesVouchers<'a, T> {
    transport: &'a Transport,
    path: &'static str,
    record: PhantomData<fn() -> T>,
}

impl<'a, T: Record> SalesVouchers<'a, T> {
    pub(crate) fn new(transport: &'a Transport, path: &'static str) -> Self {
        Self {
            transport,
            path,
            record: PhantomData,
        }
    }

    pub async fn get(&self, id: &str) -> Result<T> {
        self.transport
            .get(&path(self.path, id)?, &Query::new())
            .await
    }

    pub async fn render_document(&self, id: &str) -> Result<Document> {
        let path = format!("{}/document", path(self.path, id)?);
        self.transport.get(&path, &Query::new()).await
    }

    pub async fn download(&self, id: &str, accept: MediaType) -> Result<DownloadedFile> {
        let path = format!("{}/file", path(self.path, id)?);
        self.transport.download(&path, accept).await
    }

    async fn create_voucher(
        &self,
        data: &(impl serde::Serialize + Sync),
        finalize: bool,
        preceding: Option<&str>,
    ) -> Result<ActionResult> {
        let mut query = Query::new();
        filter(&mut query, "finalize", finalize.then_some(true));
        if let Some(id) = preceding.filter(|id| !id.is_empty()) {
            validate_uuid(id)?;
            query.push(("precedingSalesVoucherId", id.to_owned()));
        }
        self.transport
            .write(Method::POST, self.path, &query, data)
            .await
    }
}

impl Invoices<'_> {
    pub async fn create(
        &self,
        invoice: &Invoice,
        finalize: bool,
        preceding_sales_voucher_id: Option<&str>,
    ) -> Result<ActionResult> {
        validate_line_items(&invoice.line_items, false)?;
        self.create_voucher(invoice, finalize, preceding_sales_voucher_id)
            .await
    }
}

impl Quotations<'_> {
    pub async fn create(&self, quotation: &Quotation, finalize: bool) -> Result<ActionResult> {
        self.create_voucher(quotation, finalize, None).await
    }
}

impl CreditNotes<'_> {
    pub async fn create(
        &self,
        credit_note: &CreditNote,
        finalize: bool,
        preceding_sales_voucher_id: Option<&str>,
    ) -> Result<ActionResult> {
        validate_line_items(&credit_note.line_items, true)?;
        self.create_voucher(credit_note, finalize, preceding_sales_voucher_id)
            .await
    }
}

fn validate_line_items(items: &[LineItem], credit_note: bool) -> Result<()> {
    for item in items {
        if item.sub_items.is_some() || item.optional.is_some() || item.alternative.is_some() {
            return Err(Error::InvalidArgument(
                "Only quotations accept subItems, optional and alternative.",
            ));
        }
        if credit_note && item.discount_percentage.is_some() {
            return Err(Error::InvalidArgument(
                "Credit notes do not accept line-item discountPercentage.",
            ));
        }
    }
    Ok(())
}

pub struct Files<'a>(pub(crate) &'a Transport);

impl Files<'_> {
    pub async fn upload(&self, filename: &str, contents: &[u8]) -> Result<UploadResult> {
        self.0.upload(filename, contents).await
    }

    pub async fn download(&self, id: &str, accept: MediaType) -> Result<DownloadedFile> {
        self.0.download(&path("files", id)?, accept).await
    }
}

pub struct EventSubscriptions<'a>(pub(crate) &'a Transport);

impl EventSubscriptions<'_> {
    const PATH: &str = "event-subscriptions";

    pub async fn get(&self, id: &str) -> Result<EventSubscription> {
        self.0.get(&path(Self::PATH, id)?, &Query::new()).await
    }

    pub async fn list(&self) -> Result<Vec<EventSubscription>> {
        let list: SubscriptionList = self.0.get(Self::PATH, &Query::new()).await?;
        Ok(list.content)
    }

    pub async fn create(&self, input: &SubscriptionInput) -> Result<ActionResult> {
        input.validate()?;
        self.0
            .write(Method::POST, Self::PATH, &Query::new(), input)
            .await
    }

    pub async fn delete(&self, id: &str) -> Result<()> {
        self.0.delete(&path(Self::PATH, id)?).await
    }

    pub async fn update(&self, id: &str, input: &SubscriptionInput) -> Result<ActionResult> {
        input.validate()?;
        self.delete(id).await?;
        self.create(input)
            .await
            .map_err(|source| Error::SubscriptionReplacementFailed {
                deleted_id: id.to_owned(),
                source: Box::new(source),
            })
    }
}

#[derive(Deserialize)]
struct SubscriptionList {
    #[serde(deserialize_with = "object_list")]
    content: Vec<EventSubscription>,
}

impl Record for SubscriptionList {}
