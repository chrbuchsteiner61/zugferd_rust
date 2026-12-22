//! Empty optional values must not show up in the generated XML.

use zugferd::components::enums::identifier_scheme_code::IdentifierSchemeCode;
use zugferd::components::enums::unit_code::UnitCode;
use zugferd::{
    ApplicableTradeTax, AssociatedDocumentLineDocument, BilledQuantity, BuildConfig, CountryCode,
    CurrencyCode, GlobalID, IncludedSupplyChainTradeLineItem, InvoiceBuilder, InvoiceTypeCode,
    NetPriceProductTradePrice, SpecificationLevel, SpecifiedLineTradeAgreement,
    SpecifiedLineTradeDelivery, SpecifiedLineTradeSettlement, SpecifiedTradeProduct,
    SpecifiedTradeSettlementLineMonetarySummation, VATCategoryCode,
};

fn date(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
    chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn minimum_builder<'a>(buyer_ref: &'a str, legal_org: &'a str) -> InvoiceBuilder<'a> {
    let mut b = InvoiceBuilder::new();
    b.set_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
        .set_invoice_nr("INV-1")
        .set_date_of_issue(date(2024, 8, 10))
        .set_buyer_reference(buyer_ref)
        .set_sellers_name("Seller Corp.")
        .set_sellers_specified_legal_organization(legal_org)
        .set_sellers_postal_trade_address_country_code(CountryCode::Germany)
        .set_sellers_specified_tax_registration("DE123456789")
        .set_buyers_name("Buyer Inc.")
        .set_buyers_specified_legal_organization(legal_org)
        .set_buyers_order_specified_document("OD-1")
        .set_invoice_currency_code(CurrencyCode::Euro)
        .set_monetary_summation_tax_basis_total_amount(100.0)
        .set_monetary_summation_tax_total_amount(19.0)
        .set_monetary_summation_grand_total_amount(119.0)
        .set_monetary_summation_due_payable_amount(119.0);
    b
}

#[test]
fn empty_strings_are_omitted() {
    let xml = minimum_builder("", "  ")
        .to_xml_string(SpecificationLevel::Minimum)
        .expect("invoice should build");
    assert!(!xml.contains("BuyerReference"), "{xml}");
    assert!(!xml.contains("SpecifiedLegalOrganization"), "{xml}");
    assert!(!xml.contains("IncludedNote"), "{xml}");
    assert!(!xml.contains("<ram:LineOne"), "{xml}");
}

#[test]
fn non_empty_strings_are_kept() {
    let xml = minimum_builder("BR-7890", "LegalOrg-001")
        .to_xml_string(SpecificationLevel::Minimum)
        .expect("invoice should build");
    assert!(
        xml.contains("<ram:BuyerReference>BR-7890</ram:BuyerReference>"),
        "{xml}"
    );
    assert!(xml.contains("LegalOrg-001"), "{xml}");
}

#[test]
fn payment_card_id_is_emitted_without_cardholder_name() {
    let mut builder = full_builder();
    builder
        .set_specified_trade_settlement_payment_means_type_code("54")
        .set_financial_card_id("CARD-123");

    let xml = builder.to_xml_string(SpecificationLevel::En16931).unwrap();
    assert!(
        xml.contains("<ram:ApplicableTradeSettlementFinancialCard><ram:ID>CARD-123</ram:ID></ram:ApplicableTradeSettlementFinancialCard>"),
        "{xml}"
    );
    assert!(!xml.contains("CardholderName"), "{xml}");
}

#[test]
fn payer_and_payee_ibans_are_omitted_when_blank() {
    let mut builder = minimum_builder("", "");
    builder
        .set_payer_financial_account_ibanid(" ")
        .set_payee_ibanid(" ");

    let xml = builder
        .to_xml_string(SpecificationLevel::Minimum)
        .expect("invoice without IBANs should build");
    assert!(!xml.contains("PayerPartyDebtorFinancialAccount"), "{xml}");
    assert!(!xml.contains("PayeePartyCreditorFinancialAccount"), "{xml}");
    assert!(!xml.contains("<ram:IBANID>"), "{xml}");
}

#[test]
fn payer_and_payee_ibans_remain_separate_optional_fields() {
    let mut payer_only = without_lines_builder();
    // Direct debit: without a type code the builder assumes a credit transfer.
    payer_only
        .set_specified_trade_settlement_payment_means_type_code("59")
        .set_payer_financial_account_ibanid("DE89370400440532013000");
    let payer_xml = payer_only
        .to_xml_string(SpecificationLevel::BasicWithoutLines)
        .expect("payer IBAN-only invoice should build");
    assert!(
        payer_xml.contains("PayerPartyDebtorFinancialAccount"),
        "{payer_xml}"
    );
    assert!(
        !payer_xml.contains("PayeePartyCreditorFinancialAccount"),
        "{payer_xml}"
    );

    let mut payee_only = without_lines_builder();
    payee_only.set_payee_financial_account_ibanid("DE02120300000000202051");
    let payee_xml = payee_only
        .to_xml_string(SpecificationLevel::BasicWithoutLines)
        .expect("payee IBAN-only invoice should build");
    assert!(
        !payee_xml.contains("PayerPartyDebtorFinancialAccount"),
        "{payee_xml}"
    );
    assert!(
        payee_xml.contains("PayeePartyCreditorFinancialAccount"),
        "{payee_xml}"
    );
}

#[test]
fn both_ibans_are_optional_from_basic_wl_and_higher() {
    for level in [
        SpecificationLevel::BasicWithoutLines,
        SpecificationLevel::Basic,
        SpecificationLevel::En16931,
    ] {
        let xml = without_lines_builder()
            .to_xml_string(level)
            .expect("BASIC WL and higher profiles should allow missing IBANs");
        assert!(!xml.contains("PayerPartyDebtorFinancialAccount"), "{xml}");
        assert!(!xml.contains("PayeePartyCreditorFinancialAccount"), "{xml}");
        assert!(!xml.contains("<ram:IBANID>"), "{xml}");
    }
}

#[test]
fn direct_debit_mandate_and_due_date_can_be_set_in_either_order() {
    let due_date = date(2025, 4, 12);
    for mandate_first in [true, false] {
        let mut builder = without_lines_builder();
        if mandate_first {
            builder.set_specified_trade_payment_terms_direct_debit_mandate_id("MANDATE-123");
            builder.set_specified_trade_payment_terms_due_date(due_date);
        } else {
            builder.set_specified_trade_payment_terms_due_date(due_date);
            builder.set_specified_trade_payment_terms_direct_debit_mandate_id("MANDATE-123");
        }
        let xml = builder
            .to_xml_string(SpecificationLevel::BasicWithoutLines)
            .unwrap();
        assert!(
            xml.contains("<ram:DirectDebitMandateID>MANDATE-123</ram:DirectDebitMandateID>"),
            "{xml}"
        );
        assert!(xml.contains("20250412"), "{xml}");
    }
}

#[test]
fn payment_card_requires_nonempty_id() {
    for code in ["48", "54", "55"] {
        let mut builder = full_builder();
        builder.set_specified_trade_settlement_payment_means_type_code(code);
        let error = builder.build(SpecificationLevel::En16931).unwrap_err();
        assert!(error.contains("financial card: ID not set"), "{error}");

        builder.set_financial_card_id("  ");
        let error = builder
            .to_xml_string(SpecificationLevel::En16931)
            .unwrap_err();
        assert!(error.contains("financial card: ID not set"), "{error}");
    }

    let mut builder = full_builder();
    builder.set_financial_cardholder_name("Invoice Buyer");
    let error = builder
        .to_xml_string(SpecificationLevel::En16931)
        .unwrap_err();
    assert!(error.contains("financial card: ID not set"), "{error}");
}

/// Full invoice as required from BASIC WL upwards, with empty optional values mixed in.
fn full_builder<'a>() -> InvoiceBuilder<'a> {
    let mut b = minimum_builder("", "");
    b.set_buyers_postal_trade_address_country_code(CountryCode::Germany)
        .set_sellers_postal_trade_address_line_one("Best street")
        .set_sellers_postal_trade_address_line_two("")
        .set_sellers_postal_trade_address_line_three("  ")
        .set_sellers_postal_trade_address_postcode_code("66666")
        .set_sellers_postal_trade_address_city_name("Hometown")
        .set_buyers_postal_trade_address_line_one("Main street")
        .set_buyers_postal_trade_address_line_two("")
        .set_buyers_postal_trade_address_postcode_code("77777")
        .set_buyers_postal_trade_address_city_name("Springfield")
        .set_occurrence_date(date(2024, 7, 6))
        .set_applicable_trade_tax_basis_amount(100.0)
        .set_applicable_trade_tax_calculated_amount(19.0)
        .set_applicable_trade_tax_rate_applicable_percent(19.0)
        .set_specified_trade_payment_terms_due_date(date(2025, 4, 12))
        .set_monetary_summation_line_total_amount(100.0)
        .set_monetary_summation_charge_total_amount(0.0)
        .set_monetary_summation_allowance_total_amount(0.0)
        .add_supply_chain_trade_line_item(line_item());
    b
}

/// BASIC WL has no invoice lines.
fn without_lines_builder<'a>() -> InvoiceBuilder<'a> {
    let mut b = full_builder();
    b.set_build_config(BuildConfig {
        silently_drop_fields_below_profile: true,
    });
    b
}

fn line_item() -> IncludedSupplyChainTradeLineItem<'static> {
    IncludedSupplyChainTradeLineItem {
        associated_document_line_document: AssociatedDocumentLineDocument {
            line_id: "1",
            included_note: None,
        },
        specified_trade_product: SpecifiedTradeProduct {
            seller_assigned_id: None,
            buyer_assigned_id: None,
            characteristics: Vec::new(),
            classifications: Vec::new(),
            origin_country: None,
            global_id: Some(GlobalID {
                value: "1234567890123",
                scheme_id: IdentifierSchemeCode::GTIN,
            }),
            name: "Product 1",
            description: None,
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
            billing_period: None,
            object_reference: None,
            buyer_accounting_reference: None,
            applicable_trade_tax: ApplicableTradeTax {
                tax_point: None,
                calculated_amount: None,
                type_code: "VAT",
                category_code: VATCategoryCode::StandardRate,
                basis_amount: None,
                rate_applicable_percent: Some(19.0),
                exemption_reason: None,
                exemption_reason_code: None,
            },
            specified_trade_settlement_line_monetary_summation:
                SpecifiedTradeSettlementLineMonetarySummation {
                    line_total_amount: 100.0,
                },
            specified_trade_allowance_charge: Vec::new(),
        },
    }
}

fn assert_empty_fields_omitted(level: SpecificationLevel) {
    let xml = full_builder()
        .to_xml_string(level)
        .expect("invoice should build");
    assert!(!xml.contains("BuyerReference"), "{xml}");
    assert!(!xml.contains("SpecifiedLegalOrganization"), "{xml}");
    assert!(!xml.contains("IncludedNote"), "{xml}");
    assert!(!xml.contains("<ram:LineTwo"), "{xml}");
    assert!(!xml.contains("<ram:LineThree"), "{xml}");
    assert!(
        !xml.contains("<ram:LineTwo/>") && !xml.contains("<ram:LineThree/>"),
        "{xml}"
    );
    for kept in ["Best street", "Main street", "66666", "Springfield"] {
        assert!(xml.contains(kept), "missing {kept}: {xml}");
    }
}

#[test]
fn basic_omits_empty_fields() {
    assert_empty_fields_omitted(SpecificationLevel::Basic);
}

#[test]
fn en16931_omits_empty_fields() {
    assert_empty_fields_omitted(SpecificationLevel::En16931);
}

#[test]
fn creditor_reference_id_is_written_and_blank_is_not() {
    let mut builder = without_lines_builder();
    builder.set_creditor_reference_id("DE98ZZZ09999999999");
    let xml = builder
        .to_xml_string(SpecificationLevel::BasicWithoutLines)
        .unwrap();
    assert!(
        xml.contains("<ram:CreditorReferenceID>DE98ZZZ09999999999</ram:CreditorReferenceID>"),
        "{xml}"
    );

    let mut builder = without_lines_builder();
    builder.set_creditor_reference_id("  ");
    let xml = builder
        .to_xml_string(SpecificationLevel::BasicWithoutLines)
        .unwrap();
    assert!(!xml.contains("CreditorReferenceID"), "{xml}");
}

#[test]
fn preceding_invoice_is_written_after_the_monetary_summation_and_blank_is_not() {
    let date = chrono::NaiveDate::from_ymd_opt(2025, 5, 2).unwrap();
    let mut builder = without_lines_builder();
    builder.set_preceding_invoice("RE-1", date);
    let xml = builder
        .to_xml_string(SpecificationLevel::BasicWithoutLines)
        .unwrap();
    assert!(
        xml.contains("</ram:SpecifiedTradeSettlementHeaderMonetarySummation>\n<ram:InvoiceReferencedDocument>\n<ram:IssuerAssignedID>RE-1</ram:IssuerAssignedID>")
            || xml.contains("</ram:SpecifiedTradeSettlementHeaderMonetarySummation><ram:InvoiceReferencedDocument><ram:IssuerAssignedID>RE-1</ram:IssuerAssignedID>"),
        "{xml}"
    );
    assert!(xml.contains(">20250502</qdt:DateTimeString>"), "{xml}");

    let mut builder = without_lines_builder();
    builder.set_preceding_invoice("  ", date);
    let xml = builder
        .to_xml_string(SpecificationLevel::BasicWithoutLines)
        .unwrap();
    assert!(!xml.contains("InvoiceReferencedDocument"), "{xml}");
}

#[test]
fn buyer_tax_registration_is_written_and_blank_is_not() {
    let mut builder = without_lines_builder();
    builder.set_buyers_specified_tax_registration("DE987654321");
    let xml = builder
        .to_xml_string(SpecificationLevel::BasicWithoutLines)
        .unwrap();
    let buyer = &xml
        [xml.find("<ram:BuyerTradeParty>").unwrap()..xml.find("</ram:BuyerTradeParty>").unwrap()];
    assert!(
        buyer.contains("<ram:SpecifiedTaxRegistration><ram:ID schemeID=\"VA\">DE987654321</ram:ID></ram:SpecifiedTaxRegistration>"),
        "{buyer}"
    );

    let mut builder = without_lines_builder();
    builder.set_buyers_specified_tax_registration("  ");
    let xml = builder
        .to_xml_string(SpecificationLevel::BasicWithoutLines)
        .unwrap();
    let buyer = &xml
        [xml.find("<ram:BuyerTradeParty>").unwrap()..xml.find("</ram:BuyerTradeParty>").unwrap()];
    assert!(!buyer.contains("SpecifiedTaxRegistration"), "{buyer}");
}
