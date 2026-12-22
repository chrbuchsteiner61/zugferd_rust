use chrono::NaiveDate;
use std::fmt;

use serde::Serialize;

use crate::components::enums::{currency_code::CurrencyCode, invoice_type_code::InvoiceTypeCode};
use crate::components::structs::*;

mod assembly;
mod document;
mod line_items;
mod parties;
mod settlement;
mod tax;
mod validation;

// Error Handling

#[derive(Debug)]
pub enum InvoiceBuilderError {
    MissingField(String),
}

impl fmt::Display for InvoiceBuilderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvoiceBuilderError::MissingField(field) => write!(f, "Missing field: {}", field),
        }
    }
}

impl std::error::Error for InvoiceBuilderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            InvoiceBuilderError::MissingField(_) => None,
        }
    }
}

/// Options for building an invoice.
#[derive(Clone, Copy, Debug, Default)]
pub struct BuildConfig {
    /// `false`: a field the profile does not allow is an error.
    /// `true`: the field is left out of the XML.
    pub silently_drop_fields_below_profile: bool,
}

#[derive(Serialize, Clone)]
pub struct InvoiceBuilder<'invoice_builder> {
    //Minimum specification
    // BT-23
    business_process: Option<&'invoice_builder str>,
    // BT-24
    invoice_type_code: Option<InvoiceTypeCode>,
    // BT-1
    invoice_nr: Option<&'invoice_builder str>,
    // BT-2
    date_of_issue: Option<DateTimeString<'invoice_builder>>,
    // BT-
    document_notes: Option<Vec<IncludedNote>>,
    // BT-10
    buyer_reference: Option<&'invoice_builder str>,
    // BT-27
    sellers_name: Option<&'invoice_builder str>,
    // BT-30
    sellers_specified_legal_organization: Option<&'invoice_builder str>,
    // BT-31
    sellers_specified_tax_registration: Option<&'invoice_builder str>,
    // BT-40 --- Laendercode des Verkäufers - nicht explizit
    //buyer information
    // BT-44
    buyers_name: Option<&'invoice_builder str>,
    // BT-47
    buyers_specified_legal_organization: Option<&'invoice_builder str>,
    buyers_specified_tax_registration: Option<&'invoice_builder str>,
    buyers_order_specified_document: Option<&'invoice_builder str>,
    occurrence_date: Option<DateTimeString<'invoice_builder>>,
    invoice_currency_code: Option<CurrencyCode>,
    // BT-110
    tax_total_amount: Option<f64>,
    // BT-115
    monetary_summation: SpecifiedTradeSettlementHeaderMonetarySummation,

    //Basic WL specification
    
    applicable_trade_tax: Vec<ApplicableTradeTax<'invoice_builder>>,
    sellers_postal_trade_address: PostalTradeAddress<'invoice_builder>,
    buyers_postal_trade_address: PostalTradeAddress<'invoice_builder>,
    monetary_summation_line_total_amount: Option<f64>,
    monetary_summation_charge_total_amount: Option<f64>,
    monetary_summation_allowance_total_amount: Option<f64>,
    specified_trade_settlement_payment_means: Vec<SpecifiedTradeSettlementPaymentMeans<'invoice_builder>>,
    specified_trade_settlement_payment_means_type_code: Option<&'invoice_builder str>,
    payer_financial_account_ibanid: Option<&'invoice_builder str>,
    payee_financial_account_ibanid: Option<&'invoice_builder str>,
    payee_financial_account_proprietary_id: Option<&'invoice_builder str>,
    specified_trade_payment_terms: Option<SpecifiedTradePaymentTerms<'invoice_builder>>,
    specified_trade_allowance_charge: Vec<SpecifiedTradeAllowanceCharge<'invoice_builder>>,
    billing_specified_period: Option<BillingSpecifiedPeriod>,
    creditor_reference_id: Option<&'invoice_builder str>,
    preceding_invoice: Option<(&'invoice_builder str, NaiveDate)>,

    //Basic specification
    included_supply_chain_trade_line_items: Vec<IncludedSupplyChainTradeLineItem<'invoice_builder>>,

    //EN 16931 specification
    //Payment information according to EN 16931 specification
    specified_trade_settlement_payment_means_information: Option<&'invoice_builder str>,
    applicable_settlement_financial_card: Option<FinancialCard<'invoice_builder>>,
    payee_financial_account_info: Option<PayeeFinancialAccountInfo<'invoice_builder>>,
    // parties according to EN 16931 specification
    buyer_trade_party_trading_business_name: Option<&'invoice_builder str>,
    buyers_defined_trade_contact: Option<TradeContact<'invoice_builder>>,
    sellers_description: Option<&'invoice_builder str>,
    seller_trade_party_trading_business_name: Option<&'invoice_builder str>,
    sellers_defined_trade_contact: Option<TradeContact<'invoice_builder>>,

    seller_region: Option<&'invoice_builder str>,
    buyer_region: Option<&'invoice_builder str>,
    tax_representative: Option<TaxRepresentative<'invoice_builder>>,
    ship_to: Option<ShipTo<'invoice_builder>>,
    seller_order_reference: Option<&'invoice_builder str>,
    tender_reference: Option<&'invoice_builder str>,
    object_reference: Option<ObjectReference<'invoice_builder>>,
    supporting_documents: Vec<SupportingDocument<'invoice_builder>>,
    project: Option<ProjectReference<'invoice_builder>>,
    receiving_advice_reference: Option<&'invoice_builder str>,
    accounting_currency_tax: Option<TaxTotalAmount>,
    tax_point: Option<TaxPoint<'invoice_builder>>,

    #[serde(skip)]
    build_config: BuildConfig,
}

impl<'invoice_builder> Default for InvoiceBuilder<'invoice_builder> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'invoice_builder> InvoiceBuilder<'invoice_builder> {
    /// Sets the build options.
    pub fn set_build_config(&mut self, config: BuildConfig) -> &mut Self {
        self.build_config = config;
        self
    }

    pub fn new() -> Self {
        Self {
            // ??????
            specified_trade_settlement_payment_means: Vec::new(),
            business_process: None,
            invoice_type_code: None,
            invoice_nr: None,
            date_of_issue: None,
            document_notes: None,
            buyer_reference: None,
            sellers_name: None,
            sellers_specified_legal_organization: None,
            sellers_specified_tax_registration: None,
            buyers_name: None,
            buyers_specified_legal_organization: None,
            buyers_specified_tax_registration: None,
            buyers_order_specified_document: None,
            occurrence_date: None,
            invoice_currency_code: None,
            tax_total_amount: None,
            monetary_summation: SpecifiedTradeSettlementHeaderMonetarySummation::default(),

            applicable_trade_tax: Vec::new(),
            sellers_postal_trade_address: PostalTradeAddress::default(),
            buyers_postal_trade_address: PostalTradeAddress::default(),
            monetary_summation_line_total_amount: None,
            monetary_summation_charge_total_amount: None,
            monetary_summation_allowance_total_amount: None,
            specified_trade_settlement_payment_means_type_code: None,
            specified_trade_settlement_payment_means_information: None,
            applicable_settlement_financial_card: None,
            payer_financial_account_ibanid: None,
            payee_financial_account_ibanid: None,
            payee_financial_account_proprietary_id: None,
            payee_financial_account_info: None,
            specified_trade_payment_terms: None,
            specified_trade_allowance_charge: Vec::new(),
            billing_specified_period: None,
            creditor_reference_id: None,
            preceding_invoice: None,

            included_supply_chain_trade_line_items: Vec::new(),
            buyer_trade_party_trading_business_name: None,
            buyers_defined_trade_contact: None,
            sellers_description: None,
            seller_trade_party_trading_business_name: None,
            sellers_defined_trade_contact: None,
            seller_region: None,
            buyer_region: None,
            tax_representative: None,
            ship_to: None,
            seller_order_reference: None,
            tender_reference: None,
            object_reference: None,
            supporting_documents: Vec::new(),
            project: None,
            receiving_advice_reference: None,
            accounting_currency_tax: None,
            tax_point: None,
            build_config: BuildConfig::default(),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::components::enums::country_code::CountryCode;
    use crate::components::enums::unit_code::UnitCode;

    #[test]
    /// Tests if a minimum invoice can be built without specifying the legal organization
    fn test_all_fields_are_set_legal_organization() {
        let specification_level =
            crate::components::enums::specification_level::SpecificationLevel::Minimum;

        let sum_net: f64 = 100.0;
        let tax: f64 = sum_net * 19.0 / 100.0;
        let sum_gross: f64 = sum_net + tax;
        let customer_paid_already: f64 = 50.0;

        let mut invoice_builder = InvoiceBuilder::new();

        invoice_builder
            .set_business_process("process1")
            .set_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
            .set_invoice_nr("INV-123456")
            .set_date_of_issue(chrono::NaiveDate::from_ymd_opt(2024, 8, 10).unwrap())
            .set_buyer_reference("BR-7890")
            .set_sellers_name("Seller Corp.")
            // .set_sellers_specified_legal_organization("LegalOrg-001")
            .set_sellers_postal_trade_address_country_code(CountryCode::Germany)
            .set_sellers_specified_tax_registration("DE123456789")
            .set_buyers_name("Buyer Inc.")
            // .set_buyers_specified_legal_organization("LegalOrg-002")
            .set_buyers_order_specified_document("")
            .set_invoice_currency_code(CurrencyCode::Euro)
            .set_monetary_summation_tax_basis_total_amount(sum_net)
            .set_monetary_summation_tax_total_amount(tax)
            .set_monetary_summation_grand_total_amount(sum_gross)
            .set_monetary_summation_due_payable_amount(sum_gross - customer_paid_already);

        assert!(invoice_builder
            .all_fields_are_set(specification_level)
            .is_ok());
        assert!(invoice_builder.build(specification_level).is_ok());
    }

    #[test]
    fn test_payment_account_details_are_emitted() {
        let specification_level =
            crate::components::enums::specification_level::SpecificationLevel::En16931;

        let sum_net = 100.0;
        let tax = sum_net * 19.0 / 100.0;
        let sum_gross = sum_net + tax;

        let mut invoice_builder = InvoiceBuilder::new();
        invoice_builder
            .set_business_process("process1")
            .set_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
            .set_invoice_nr("INV-123456")
            .set_date_of_issue(chrono::NaiveDate::from_ymd_opt(2024, 8, 10).unwrap())
            .set_buyer_reference("BR-7890")
            .set_sellers_name("Seller Corp.")
            .set_sellers_postal_trade_address_country_code(CountryCode::Germany)
            .set_sellers_specified_tax_registration("DE123456789")
            .set_buyers_name("Buyer Inc.")
            .set_buyers_order_specified_document("")
            .set_invoice_currency_code(CurrencyCode::Euro)
            .set_monetary_summation_tax_basis_total_amount(sum_net)
            .set_monetary_summation_tax_total_amount(tax)
            .set_monetary_summation_grand_total_amount(sum_gross)
            .set_monetary_summation_due_payable_amount(sum_gross)
            .set_payer_financial_account_ibanid("DE89370400440532013000")
            .set_payee_ibanid("DE02120300000000202051")
            .set_payee_account_name("Someone's Account")
            .set_payee_financial_account_proprietary_id("ACC-123")
            .set_payee_financial_institution_bic_id("COBADEFFXXX");
        set_required_en16931_data(&mut invoice_builder);
        let xml = invoice_builder.to_xml_string(specification_level).unwrap();

        assert!(xml.contains("<ram:TypeCode>30</ram:TypeCode>"));
        assert!(xml.contains("<ram:IBANID>DE89370400440532013000</ram:IBANID>"));
        assert!(xml.contains("<ram:IBANID>DE02120300000000202051</ram:IBANID>"));
        assert!(xml.contains("<ram:AccountName>Someone's Account</ram:AccountName>"));
        assert!(xml.contains("<ram:ProprietaryID>ACC-123</ram:ProprietaryID>"));
        assert!(xml.contains("<ram:BICID>COBADEFFXXX</ram:BICID>"));
    }

    #[test]
    fn test_payment_means_fields_are_emitted_without_account_details() {
        let specification_level =
            crate::components::enums::specification_level::SpecificationLevel::En16931;

        let mut invoice_builder = InvoiceBuilder::new();
        invoice_builder
            .set_business_process("process1")
            .set_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
            .set_invoice_nr("INV-123456")
            .set_date_of_issue(chrono::NaiveDate::from_ymd_opt(2024, 8, 10).unwrap())
            .set_buyer_reference("BR-7890")
            .set_sellers_name("Seller Corp.")
            .set_sellers_postal_trade_address_country_code(CountryCode::Germany)
            .set_sellers_specified_tax_registration("DE123456789")
            .set_buyers_name("Buyer Inc.")
            .set_buyers_order_specified_document("")
            .set_invoice_currency_code(CurrencyCode::Euro)
            .set_monetary_summation_tax_basis_total_amount(100.0)
            .set_monetary_summation_tax_total_amount(19.0)
            .set_monetary_summation_grand_total_amount(119.0)
            .set_monetary_summation_due_payable_amount(119.0)
            .set_specified_trade_settlement_payment_means_type_code("58")
            .set_specified_trade_settlement_payment_means_information("SEPA transfer")
            .set_financial_card_id("CARD-123")
            .set_financial_cardholder_name("Invoice Buyer")
            // BR-61: a credit transfer needs the payee account.
            .set_payee_ibanid("DE02120300000000202051");

        set_required_en16931_data(&mut invoice_builder);
        let xml = invoice_builder.to_xml_string(specification_level).unwrap();
        assert!(xml.contains("<ram:TypeCode>58</ram:TypeCode>"));
        assert!(xml.contains("<ram:Information>SEPA transfer</ram:Information>"));
        assert!(xml.contains("<ram:ID>CARD-123</ram:ID>"));
        assert!(xml.contains("<ram:CardholderName>Invoice Buyer</ram:CardholderName>"));
    }

    fn set_required_en16931_data(builder: &mut InvoiceBuilder<'_>) {
        let date = chrono::NaiveDate::from_ymd_opt(2024, 8, 10).unwrap();
        builder
            .set_sellers_postal_trade_address_line_one("Best street")
            .set_sellers_postal_trade_address_postcode_code("66666")
            .set_sellers_postal_trade_address_city_name("Hometown")
            .set_buyers_postal_trade_address_country_code(CountryCode::Germany)
            .set_buyers_postal_trade_address_line_one("Main street")
            .set_buyers_postal_trade_address_postcode_code("77777")
            .set_buyers_postal_trade_address_city_name("Springfield")
            .set_buyers_order_specified_document("OD-1")
            .set_occurrence_date(date)
            .set_specified_trade_payment_terms_due_date(date)
            .set_applicable_trade_tax_basis_amount(100.0)
            .set_applicable_trade_tax_calculated_amount(19.0)
            .set_applicable_trade_tax_rate_applicable_percent(19.0)
            .set_monetary_summation_line_total_amount(100.0)
            .set_monetary_summation_charge_total_amount(0.0)
            .set_monetary_summation_allowance_total_amount(0.0)
            .add_supply_chain_trade_line_item(line_item());
    }

    fn line_item() -> IncludedSupplyChainTradeLineItem<'static> {
        IncludedSupplyChainTradeLineItem {
            associated_document_line_document: AssociatedDocumentLineDocument {
                line_id: "1",
                included_note: None,
            },
            specified_trade_product: SpecifiedTradeProduct {
                global_id: None,
                seller_assigned_id: None,
                buyer_assigned_id: None,
                name: "Product 1",
                description: None,
                characteristics: Vec::new(),
                classifications: Vec::new(),
                origin_country: None,
            },
            specified_line_trade_agreement: SpecifiedLineTradeAgreement {
                buyer_order_line_id: None,
                gross_price_product_trade_price: None,
                net_price_product_trade_price: NetPriceProductTradePrice {
                    charge_amount: 100.0,
                },
            },
            specified_line_trade_delivery: SpecifiedLineTradeDelivery {
                billed_quantity: BilledQuantity {
                    value: 1.0,
                    unit_code: UnitCode::Piece,
                },
            },
            specified_line_trade_settlement: SpecifiedLineTradeSettlement {
                applicable_trade_tax: ApplicableTradeTax {
                    rate_applicable_percent: Some(19.0),
                    ..Default::default()
                },
                billing_period: None,
                specified_trade_allowance_charge: Vec::new(),
                specified_trade_settlement_line_monetary_summation:
                    SpecifiedTradeSettlementLineMonetarySummation {
                        line_total_amount: 100.0,
                    },
                object_reference: None,
                buyer_accounting_reference: None,
            },
        }
    }
}
