use super::context_document::DateTimeString;
use super::line_item::{BillingSpecifiedPeriod, ChargeIndicator};
use super::payment::{SpecifiedTradePaymentTerms, SpecifiedTradeSettlementPaymentMeans};
use super::serde_helpers::f64_format;
use super::serde_helpers::format_f64_option;
use crate::components::enums::{
    allowance_charge_reason_code::AllowanceChargeReasonCode, charge_codes_untdid7161::ChargeCode,
    currency_code::CurrencyCode, vat_category_code::VATCategoryCode,
};
use chrono::NaiveDate;
use serde::{Serialize, Serializer};

#[derive(Serialize, Clone, Debug)]
pub struct ApplicableHeaderTradeSettlement<'invoice> {
    /// `BT-90`: Bank assigned creditor identifier (SEPA).
    #[serde(
        rename = "ram:CreditorReferenceID",
        skip_serializing_if = "Option::is_none"
    )]
    pub creditor_reference_id: Option<&'invoice str>,

    /// BT-6, given together with the accounting currency VAT total.
    #[serde(
        rename = "ram:TaxCurrencyCode",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_currency_code: Option<CurrencyCode>,

    #[serde(rename = "ram:InvoiceCurrencyCode")]
    pub invoice_currency_code: CurrencyCode,

    #[serde(rename = "ram:SpecifiedTradeSettlementPaymentMeans")]
    pub specified_trade_settlement_payment_means:
        Vec<SpecifiedTradeSettlementPaymentMeans<'invoice>>,

    #[serde(
        rename = "ram:ApplicableTradeTax",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub applicable_trade_tax: Vec<ApplicableTradeTax<'invoice>>,

    /// BG-14: invoicing period (BT-73 start, BT-74 end).
    #[serde(
        rename = "ram:BillingSpecifiedPeriod",
        skip_serializing_if = "Option::is_none"
    )]
    pub billing_specified_period: Option<BillingSpecifiedPeriod>,

    #[serde(rename = "ram:SpecifiedTradeAllowanceCharge")]
    pub specified_trade_allowance_charge: Vec<SpecifiedTradeAllowanceCharge<'invoice>>,

    #[serde(
        rename = "ram:SpecifiedTradePaymentTerms",
        skip_serializing_if = "Option::is_none"
    )]
    pub specified_trade_payment_terms: Option<SpecifiedTradePaymentTerms<'invoice>>,

    #[serde(rename = "ram:SpecifiedTradeSettlementHeaderMonetarySummation")]
    pub specified_trade_settlement_header_monetary_summation:
        SpecifiedTradeSettlementHeaderMonetarySummation,

    /// BG-3: reference to a preceding invoice (BT-25, BT-26).
    #[serde(
        rename = "ram:InvoiceReferencedDocument",
        skip_serializing_if = "Option::is_none"
    )]
    pub invoice_referenced_document: Option<InvoiceReferencedDocument<'invoice>>,
}

/// BG-3: the invoice that is corrected or cancelled by this document.
#[derive(Serialize, Clone, Debug)]
pub struct InvoiceReferencedDocument<'invoice> {
    /// BT-25: number of the preceding invoice.
    #[serde(rename = "ram:IssuerAssignedID")]
    pub issuer_assigned_id: &'invoice str,

    /// BT-26: issue date of the preceding invoice.
    #[serde(
        rename = "ram:FormattedIssueDateTime",
        skip_serializing_if = "Option::is_none"
    )]
    pub formatted_issue_date_time: Option<FormattedIssueDateTime<'invoice>>,
}

#[derive(Serialize, Clone, Debug)]
pub struct FormattedIssueDateTime<'invoice> {
    #[serde(rename = "qdt:DateTimeString")]
    pub date_time_string: DateTimeString<'invoice>,
}

#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedTradeAllowanceCharge<'invoice> {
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
    #[serde(rename = "ram:CategoryTradeTax")]
    pub category_trade_tax: CategoryTradeTax<'invoice>,
}

#[derive(Serialize, Clone, Copy, Debug)]
pub struct CategoryTradeTax<'invoice> {
    #[serde(rename = "ram:TypeCode")]
    pub type_code: &'invoice str,
    #[serde(rename = "ram:CategoryCode")]
    pub category_code: VATCategoryCode,
    #[serde(
        rename = "ram:RateApplicablePercent",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub rate_applicable_percent: Option<f64>,
}

/// A set of financial information that contains information about the VAT in different categories, sets and exemption reasons
///
/// BG-23
#[derive(Serialize, Clone, Copy, Debug)]
pub struct ApplicableTradeTax<'invoice> {
    /// The total amount of tax that has to be paid for this tax category
    ///
    /// BT-117
    #[serde(
        rename = "ram:CalculatedAmount",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub calculated_amount: Option<f64>,
    /// Should always be "VAT"
    ///
    /// BT-118-0
    #[serde(rename = "ram:TypeCode")]
    pub type_code: &'invoice str,
    /// Reason why this amount is excempt from VAT or why no VAT is calculated
    ///
    /// BT-120
    #[serde(
        rename = "ram:ExemptionReason",
        skip_serializing_if = "Option::is_none"
    )]
    pub exemption_reason: Option<&'invoice str>,
    /// Sum of all netto amoounts
    ///
    /// BT-116
    #[serde(
        rename = "ram:BasisAmount",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub basis_amount: Option<f64>,
    /// Identifies a VAT category, has to match [Self::rate_applicable_percent]
    ///
    /// BT 118
    #[serde(rename = "ram:CategoryCode")]
    pub category_code: VATCategoryCode,
    /// Identifies the reason why VAT is not applied
    ///
    /// BT-121
    #[serde(
        rename = "ram:ExemptionReasonCode",
        skip_serializing_if = "Option::is_none"
    )]
    pub exemption_reason_code: Option<&'invoice str>,
    /// VAT point date (BT-7) or its code (BT-8); only in the VAT breakdown.
    #[serde(rename = "$value", skip_serializing_if = "Option::is_none")]
    pub tax_point: Option<TaxPoint<'invoice>>,
    /// VAT percentage, has to match [Self::category_code]
    ///
    /// BT-119
    #[serde(
        rename = "ram:RateApplicablePercent",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub rate_applicable_percent: Option<f64>,
}

impl<'invoice> Default for ApplicableTradeTax<'invoice> {
    fn default() -> Self {
        Self {
            calculated_amount: None,
            type_code: "VAT",
            basis_amount: None,
            category_code: VATCategoryCode::StandardRate,
            rate_applicable_percent: None,
            exemption_reason: None,
            exemption_reason_code: None,
            tax_point: None,
        }
    }
}

/// `BG-22`: A group of business terms providing the monetary totals for the Invoice.
#[derive(Serialize, Clone, Debug, Default)]
pub struct SpecifiedTradeSettlementHeaderMonetarySummation {
    /// `BT-106`: Sum of all Invoice line net amounts in the Invoice.
    #[serde(
        rename = "ram:LineTotalAmount",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub line_total_amount: Option<f64>,
    /// `BT-108`: Sum of all charges on document level in the Invoice.
    #[serde(
        rename = "ram:ChargeTotalAmount",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub charge_total_amount: Option<f64>,
    /// `BT-107`: Sum of all allowances on document level in the Invoice.
    #[serde(
        rename = "ram:AllowanceTotalAmount",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub allowance_total_amount: Option<f64>,

    //Required for minimum specification
    /// `BT-109`: The total amount of the Invoice without VAT.
    #[serde(
        rename = "ram:TaxBasisTotalAmount",
        serialize_with = "format_f64_option"
    )]
    pub tax_basis_total_amount: Option<f64>,
    /// `BT-110`: The total VAT amount for the Invoice.
    #[serde(rename = "ram:TaxTotalAmount", skip_serializing_if = "Option::is_none")]
    pub tax_total_amount: Option<TaxTotalAmount>,
    /// `BT-111`: The total VAT amount in the VAT accounting currency.
    #[serde(rename = "ram:TaxTotalAmount", skip_serializing_if = "Option::is_none")]
    pub accounting_tax_total_amount: Option<TaxTotalAmount>,
    /// `BT-112`: The total amount of the Invoice with VAT.
    #[serde(rename = "ram:GrandTotalAmount", serialize_with = "format_f64_option")]
    pub grand_total_amount: Option<f64>,
    /// `BT-113`: The sum of amounts paid in advance.
    #[serde(
        rename = "ram:TotalPrepaidAmount",
        serialize_with = "format_f64_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub total_prepaid_amount: Option<f64>,
    /// `BT-115`: The outstanding amount that is requested to be paid.
    #[serde(rename = "ram:DuePayableAmount", serialize_with = "format_f64_option")]
    pub due_payable_amount: Option<f64>,
}

#[derive(Serialize, Clone, Debug)]
pub struct TaxTotalAmount {
    #[serde(rename = "@currencyID")]
    pub currency_id: CurrencyCode,
    #[serde(rename = "$value", serialize_with = "f64_format")]
    pub amount: f64,
}

impl TaxTotalAmount {
    pub fn new(currency_id: CurrencyCode, amount: f64) -> Self {
        TaxTotalAmount {
            currency_id,
            amount,
        }
    }
}

/// BT-7 and BT-8 are mutually exclusive.
#[derive(Serialize, Clone, Copy, Debug)]
pub enum TaxPoint<'a> {
    #[serde(rename = "ram:TaxPointDate", serialize_with = "date_string")]
    Date(NaiveDate),
    /// VAT due-date type code: 5, 29 or 72.
    #[serde(rename = "ram:DueDateTypeCode")]
    DateCode(&'a str),
}

#[derive(Clone, Copy, Debug)]
pub enum TradeAllowanceChargeReasonCode {
    Allowance(AllowanceChargeReasonCode),
    Charge(ChargeCode),
}

impl Serialize for TradeAllowanceChargeReasonCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Allowance(code) => code.serialize(serializer),
            Self::Charge(code) => code.serialize(serializer),
        }
    }
}

fn date_string<S: Serializer>(date: &NaiveDate, serializer: S) -> Result<S::Ok, S::Error> {
    #[derive(Serialize)]
    struct Date<'a> {
        #[serde(rename = "udt:DateString")]
        value: DateTimeString<'a>,
    }
    Date {
        value: DateTimeString::new(*date),
    }
    .serialize(serializer)
}
