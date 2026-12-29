//! Enumerations with Lexware Office wire spellings.

use serde::{Deserialize, Serialize};

pub use crate::events::EventType;

// One list per enum keeps the serde name and `as_str` identical.
macro_rules! wire_enums {
    ($($(#[$meta:meta])* $name:ident { $($(#[$attr:meta])* $case:ident => $wire:literal),+ $(,)? })+) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
            pub enum $name {
                $($(#[$attr])* #[serde(rename = $wire)] $case),+
            }

            impl $name {
                pub fn as_str(self) -> &'static str {
                    match self { $(Self::$case => $wire),+ }
                }
            }
        )+
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LeadingPrice {
    Net,
    Gross,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LineItemType {
    Service,
    Material,
    Custom,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TaxType {
    Net,
    Gross,
    #[serde(rename = "vatfree")]
    VatFree,
    IntraCommunitySupply,
    ConstructionService13b,
    ExternalService13b,
    ThirdPartyCountryService,
    ThirdPartyCountryDelivery,
    PhotovoltaicEquipment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TaxSubType {
    DistanceSales,
    ElectronicServices,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ShippingType {
    Service,
    ServicePeriod,
    Delivery,
    DeliveryPeriod,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum ElectronicDocumentProfile {
    #[serde(rename = "NONE")]
    None,
    #[serde(rename = "EN16931")]
    En16931,
    XRechnung,
}

wire_enums! {
    ArticleType {
        Product => "PRODUCT",
        Service => "SERVICE",
    }

    VoucherStatus {
        Draft => "draft",
        Open => "open",
        Paid => "paid",
        PaidOff => "paidoff",
        Voided => "voided",
        Accepted => "accepted",
        Rejected => "rejected",
        Transferred => "transferred",
        SepaDebit => "sepadebit",
        Overdue => "overdue",
        Unchecked => "unchecked",
        Blank => "blank",
    }

    #[derive(Default)]
    MediaType {
        #[default]
        Any => "*/*",
        Pdf => "application/pdf",
        Xml => "application/xml",
        Jpeg => "image/jpeg",
        Png => "image/png",
    }

    VoucherType {
        SalesInvoice => "salesinvoice",
        SalesCreditNote => "salescreditnote",
        PurchaseInvoice => "purchaseinvoice",
        PurchaseCreditNote => "purchasecreditnote",
        Invoice => "invoice",
        DownPaymentInvoice => "downpaymentinvoice",
        CreditNote => "creditnote",
        OrderConfirmation => "orderconfirmation",
        Quotation => "quotation",
        DeliveryNote => "deliverynote",
    }

    PaymentStatus {
        Balanced => "balanced",
        OpenRevenue => "openRevenue",
        OpenExpense => "openExpense",
    }

    PaymentItemType {
        PartPaymentFinancialTransaction => "partPaymentFinancialTransaction",
        PartPaymentCreditNote => "partPaymentCreditNote",
        PartPaymentCashBox => "partPaymentCashBox",
        ManualPayment => "manualPayment",
        CashDiscount => "cashDiscount",
        DunningCosts => "dunningCosts",
        CurrencyConversion => "currencyConversion",
        IrrecoverableReceivable => "irrecoverableReceivable",
    }

    PostingCategoryType {
        Income => "income",
        Outgo => "outgo",
    }

    CountryTaxClassification {
        Germany => "de",
        IntraCommunity => "intraCommunity",
        ThirdPartyCountry => "thirdPartyCountry",
    }

    DistanceSalesPrinciple {
        Origin => "ORIGIN",
        Destination => "DESTINATION",
    }

    ExecutionInterval {
        Weekly => "WEEKLY",
        Biweekly => "BIWEEKLY",
        Monthly => "MONTHLY",
        Quarterly => "QUARTERLY",
        Biannually => "BIANNUALLY",
        Annually => "ANNUALLY",
    }

    ExecutionStatus {
        Active => "ACTIVE",
        Paused => "PAUSED",
        Ended => "ENDED",
    }

    RecurringTemplateSort {
        CreatedDate => "createdDate",
        UpdatedDate => "updatedDate",
        LastExecutionDate => "lastExecutionDate",
        NextExecutionDate => "nextExecutionDate",
    }

    VoucherlistSort {
        VoucherDate => "voucherDate",
        VoucherNumber => "voucherNumber",
        CreatedDate => "createdDate",
        UpdatedDate => "updatedDate",
    }

    #[derive(Default)]
    SortDirection {
        #[default]
        Descending => "DESC",
        Ascending => "ASC",
    }
}
