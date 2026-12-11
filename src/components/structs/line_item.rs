use super::agreement::ApplicableHeaderTradeAgreement;
use super::agreement::{object_reference, ObjectReference, ReferenceView};
use super::context_document::DateTimeString;
use super::delivery::ApplicableHeaderTradeDelivery;
use super::serde_helpers::f64_format;
use super::serde_helpers::f64_format_with_precision_4;
use super::serde_helpers::format_f64_option;
use super::serde_helpers::vector_is_empty;
use super::settlement::ApplicableHeaderTradeSettlement;
use super::settlement::ApplicableTradeTax;
use super::settlement::TradeAllowanceChargeReasonCode;
use crate::components::enums::{
    country_code::CountryCode, identifier_scheme_code::IdentifierSchemeCode, unit_code::UnitCode,
};
use chrono::NaiveDate;
use serde::{Serialize, Serializer};

#[derive(Serialize, Clone, Debug)]
pub struct SupplyChainTradeTransaction<'invoice> {
    #[serde(
        rename = "ram:IncludedSupplyChainTradeLineItem",
        skip_serializing_if = "vector_is_empty"
    )]
    pub included_supply_chain_trade_line_items: Vec<IncludedSupplyChainTradeLineItem<'invoice>>,
    #[serde(rename = "ram:ApplicableHeaderTradeAgreement")]
    pub applicable_header_trade_agreement: ApplicableHeaderTradeAgreement<'invoice>,
    #[serde(rename = "ram:ApplicableHeaderTradeDelivery")]
    pub applicable_header_trade_delivery: ApplicableHeaderTradeDelivery<'invoice>,
    #[serde(rename = "ram:ApplicableHeaderTradeSettlement")]
    pub applicable_header_trade_settlement: ApplicableHeaderTradeSettlement<'invoice>,
}

/// Contains information about a sigle line item on the invoice
///
/// BG-25
#[derive(Serialize, Clone, Debug)]
pub struct IncludedSupplyChainTradeLineItem<'invoice> {
    #[serde(rename = "ram:AssociatedDocumentLineDocument")]
    pub associated_document_line_document: AssociatedDocumentLineDocument<'invoice>,
    #[serde(rename = "ram:SpecifiedTradeProduct")]
    pub specified_trade_product: SpecifiedTradeProduct<'invoice>,
    #[serde(rename = "ram:SpecifiedLineTradeAgreement")]
    pub specified_line_trade_agreement: SpecifiedLineTradeAgreement<'invoice>,
    #[serde(rename = "ram:SpecifiedLineTradeDelivery")]
    pub specified_line_trade_delivery: SpecifiedLineTradeDelivery,
    #[serde(rename = "ram:SpecifiedLineTradeSettlement")]
    pub specified_line_trade_settlement: SpecifiedLineTradeSettlement<'invoice>,
}

/// Groups general line item information
///
/// BT-126-00
#[derive(Serialize, Clone, Debug)]
pub struct AssociatedDocumentLineDocument<'invoice> {
    /// A unique identifier for this line item in the invoice
    ///
    /// BT-126
    #[serde(rename = "ram:LineID")]
    pub line_id: &'invoice str,
    /// Unstructured additional information that are relevant to this line item
    ///
    /// BT-127-00
    #[serde(
        rename = "ram:IncludedNote",
        skip_serializing_if = "Option::is_none",
        serialize_with = "line_note"
    )]
    pub included_note: Option<&'invoice str>,
}

/// Groups information about the goods and services of this line item
///
/// BG-31
#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedTradeProduct<'invoice> {
    /// Identifier for this item that is valid across invoices
    ///
    /// BT-157
    #[serde(rename = "ram:GlobalID", skip_serializing_if = "Option::is_none")]
    /// A unique identifier for this item that is valid across invoices
    pub global_id: Option<GlobalID<'invoice>>,
    /// BT-155
    #[serde(
        rename = "ram:SellerAssignedID",
        skip_serializing_if = "Option::is_none"
    )]
    pub seller_assigned_id: Option<&'invoice str>,
    /// BT-156
    #[serde(
        rename = "ram:BuyerAssignedID",
        skip_serializing_if = "Option::is_none"
    )]
    pub buyer_assigned_id: Option<&'invoice str>,
    /// Name of the article
    ///
    /// BT-153
    #[serde(rename = "ram:Name")]
    /// The name of the article
    pub name: &'invoice str,
    /// BT-154
    #[serde(rename = "ram:Description", skip_serializing_if = "Option::is_none")]
    /// A description of the article
    pub description: Option<&'invoice str>,
    /// BG-32
    #[serde(rename = "ram:ApplicableProductCharacteristic")]
    pub characteristics: Vec<ProductCharacteristic<'invoice>>,
    /// BT-158
    #[serde(rename = "ram:DesignatedProductClassification")]
    pub classifications: Vec<ProductClassification<'invoice>>,
    /// BT-159
    #[serde(
        rename = "ram:OriginTradeCountry",
        skip_serializing_if = "Option::is_none",
        serialize_with = "origin_country"
    )]
    pub origin_country: Option<CountryCode>,
}

#[derive(Serialize, Clone, Debug)]
pub struct GlobalID<'invoice> {
    #[serde(rename = "@schemeID")]
    pub scheme_id: IdentifierSchemeCode,
    #[serde(rename = "$value")]
    pub value: &'invoice str,
}

impl<'invoice> GlobalID<'invoice> {
    pub fn new(scheme_id: IdentifierSchemeCode, value: &'invoice str) -> Self {
        Self { scheme_id, value }
    }
}

/// Groups pricing information about the line item
///
/// BG-29
#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedLineTradeAgreement<'invoice> {
    /// BT-132
    #[serde(
        rename = "ram:BuyerOrderReferencedDocument",
        skip_serializing_if = "Option::is_none",
        serialize_with = "order_line"
    )]
    pub buyer_order_line_id: Option<&'invoice str>,
    #[serde(
        rename = "ram:GrossPriceProductTradePrice",
        skip_serializing_if = "Option::is_none"
    )]
    pub gross_price_product_trade_price: Option<GrossPriceProductTradePrice>,
    #[serde(rename = "ram:NetPriceProductTradePrice")]
    pub net_price_product_trade_price: NetPriceProductTradePrice,
}

/// BT-148-00
#[derive(Serialize, Clone, Debug)]
pub struct GrossPriceProductTradePrice {
    /// The item price without VAT before deductions
    ///
    /// BR-28
    #[serde(rename = "ram:ChargeAmount", serialize_with = "f64_format")]
    pub charge_amount: f64,
}

/// The item price without vat with deductions and charges
///
/// BT-146-00
#[derive(Serialize, Clone, Debug)]
pub struct NetPriceProductTradePrice {
    /// Price of one item without VAT and after deductions
    ///
    /// BT-146
    #[serde(rename = "ram:ChargeAmount", serialize_with = "f64_format")]
    pub charge_amount: f64,
}

/// Groups delivery information about the line item
///
/// BT-129-00
#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedLineTradeDelivery {
    #[serde(rename = "ram:BilledQuantity")]
    pub billed_quantity: BilledQuantity,
}

/// amount of the articles that are invoiced
///
/// BT-129
#[derive(Serialize, Clone, Debug)]
pub struct BilledQuantity {
    /// Unit of the quantity
    ///
    /// BT-130
    #[serde(rename = "@unitCode")]
    pub unit_code: UnitCode,
    /// Amount of the quantity
    #[serde(rename = "$value", serialize_with = "f64_format_with_precision_4")]
    pub value: f64,
}

impl BilledQuantity {
    pub fn new(unit_code: UnitCode, value: f64) -> Self {
        Self { unit_code, value }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedLineTradeSettlement<'invoice> {
    #[serde(rename = "ram:ApplicableTradeTax")]
    pub applicable_trade_tax: ApplicableTradeTax<'invoice>,
    /// BG-26
    #[serde(
        rename = "ram:BillingSpecifiedPeriod",
        skip_serializing_if = "Option::is_none"
    )]
    pub billing_period: Option<BillingSpecifiedPeriod>,
    #[serde(rename = "ram:SpecifiedTradeAllowanceCharge")]
    pub specified_trade_allowance_charge: Vec<SpecifiedLineTradeAllowanceCharge<'invoice>>,
    #[serde(rename = "ram:SpecifiedTradeSettlementLineMonetarySummation")]
    pub specified_trade_settlement_line_monetary_summation:
        SpecifiedTradeSettlementLineMonetarySummation,
    /// BT-128
    #[serde(
        rename = "ram:AdditionalReferencedDocument",
        skip_serializing_if = "Option::is_none",
        serialize_with = "object_reference"
    )]
    pub object_reference: Option<ObjectReference<'invoice>>,
    /// BT-133
    #[serde(
        rename = "ram:ReceivableSpecifiedTradeAccountingAccount",
        skip_serializing_if = "Option::is_none",
        serialize_with = "accounting_account"
    )]
    pub buyer_accounting_reference: Option<&'invoice str>,
}

#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedLineTradeAllowanceCharge<'invoice> {
    #[serde(rename = "ram:ChargeIndicator")]
    pub charge_indicator: ChargeIndicator,
    #[serde(
        rename = "ram:CalculationPercent",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub calculation_percent: Option<f64>,
    #[serde(
        rename = "ram:BasisAmount",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub basis_amount: Option<f64>,
    #[serde(rename = "ram:ActualAmount", serialize_with = "f64_format")]
    pub actual_amount: f64,
    #[serde(rename = "ram:ReasonCode", skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<TradeAllowanceChargeReasonCode>,
    #[serde(rename = "ram:Reason", skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'invoice str>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ChargeIndicator {
    #[serde(rename = "udt:Indicator")]
    pub indicator: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedTradeSettlementLineMonetarySummation {
    #[serde(rename = "ram:LineTotalAmount", serialize_with = "f64_format")]
    pub line_total_amount: f64,
}

#[derive(Serialize, Clone, Debug)]
pub struct ProductCharacteristic<'a> {
    #[serde(rename = "ram:Description")]
    pub name: &'a str,
    #[serde(rename = "ram:Value")]
    pub value: &'a str,
}

#[derive(Clone, Debug)]
pub struct ProductClassification<'a> {
    pub code: &'a str,
    pub list_id: &'a str,
    pub list_version_id: Option<&'a str>,
}

impl Serialize for ProductClassification<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Code<'a> {
            #[serde(rename = "@listID")]
            list_id: &'a str,
            #[serde(rename = "@listVersionID", skip_serializing_if = "Option::is_none")]
            list_version_id: Option<&'a str>,
            #[serde(rename = "$value")]
            value: &'a str,
        }
        #[derive(Serialize)]
        struct Classification<'a> {
            #[serde(rename = "ram:ClassCode")]
            code: Code<'a>,
        }
        Classification {
            code: Code {
                list_id: self.list_id,
                list_version_id: self.list_version_id,
                value: self.code,
            },
        }
        .serialize(serializer)
    }
}

/// BG-26: the period an invoice line refers to.
#[derive(Clone, Copy, Debug, Default)]
pub struct BillingSpecifiedPeriod {
    /// BT-134
    pub start: Option<NaiveDate>,
    /// BT-135
    pub end: Option<NaiveDate>,
}

impl Serialize for BillingSpecifiedPeriod {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct DateTime<'a> {
            #[serde(rename = "udt:DateTimeString")]
            value: DateTimeString<'a>,
        }
        #[derive(Serialize)]
        struct Period<'a> {
            #[serde(rename = "ram:StartDateTime", skip_serializing_if = "Option::is_none")]
            start: Option<DateTime<'a>>,
            #[serde(rename = "ram:EndDateTime", skip_serializing_if = "Option::is_none")]
            end: Option<DateTime<'a>>,
        }
        let date_time = |date| DateTime {
            value: DateTimeString::new(date),
        };
        Period {
            start: self.start.map(date_time),
            end: self.end.map(date_time),
        }
        .serialize(serializer)
    }
}

fn origin_country<S: Serializer>(
    country: &Option<CountryCode>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Country {
        #[serde(rename = "ram:ID")]
        id: CountryCode,
    }
    country.map(|id| Country { id }).serialize(serializer)
}

fn order_line<S: Serializer>(id: &Option<&str>, serializer: S) -> Result<S::Ok, S::Error> {
    id.map(ReferenceView::line).serialize(serializer)
}

fn accounting_account<S: Serializer>(id: &Option<&str>, serializer: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Account<'a> {
        #[serde(rename = "ram:ID")]
        id: &'a str,
    }
    id.map(|id| Account { id }).serialize(serializer)
}

fn line_note<S: Serializer>(note: &Option<&str>, serializer: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Note<'a> {
        #[serde(rename = "ram:Content")]
        content: &'a str,
    }
    note.map(|content| Note { content }).serialize(serializer)
}
