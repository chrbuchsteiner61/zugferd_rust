use zugferd::components::enums::identifier_scheme_code::IdentifierSchemeCode;
use zugferd::components::enums::unit_code::UnitCode;
use zugferd::{
    ApplicableTradeTax, BilledQuantity, CountryCode, CurrencyCode, InvoiceBuilder, InvoiceTypeCode,
    NetPriceProductTradePrice, ProjectReference, SpecificationLevel,
    SpecifiedTradeSettlementLineMonetarySummation, TradeContact, VATCategoryCode,
};
use zugferd::{
    AssociatedDocumentLineDocument, GlobalID, IncludedSupplyChainTradeLineItem,
    SpecifiedLineTradeAgreement, SpecifiedLineTradeDelivery, SpecifiedLineTradeSettlement,
    SpecifiedTradeProduct,
};

fn main() -> Result<(), String> {
    let mut invoice_builder = InvoiceBuilder::new();

    invoice_builder
        .set_business_process("urn:fdc:peppol.eu:2017:poacc:billing:01:1.0")
        .set_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
        .set_invoice_nr("EN16931-2024-001")
        .set_date_of_issue(chrono::NaiveDate::from_ymd_opt(2024, 8, 10).unwrap())
        .set_buyer_reference("BR-EN16931-001")
        .set_sellers_name("Seller Corp.")
        .set_seller_trade_party_trading_business_name("Seller Trading")
        .set_sellers_description("European software and consulting provider")
        .set_sellers_specified_legal_organization("DE-HRB-123456")
        .set_sellers_postal_trade_address_line_one("Best street 3")
        .set_sellers_postal_trade_address_postcode_code("66666")
        .set_sellers_postal_trade_address_city_name("Hometown")
        .set_sellers_postal_trade_address_country_code(CountryCode::Germany)
        .set_sellers_specified_tax_registration("DE123456789")
        .set_seller_contact(TradeContact {
            person_name: Some("Anna Seller"),
            department_name: None,
            telephone: Some("+49 123 456789"),
            email: Some("billing@seller.example"),
        })
        .set_buyers_name("Buyer Inc.")
        .set_buyer_trade_party_trading_business_name("Buyer Trading")
        .set_buyers_specified_legal_organization("US-DE-987654")
        .set_buyers_postal_trade_address_line_one("Main street 18")
        .set_buyers_postal_trade_address_postcode_code("777777")
        .set_buyers_postal_trade_address_city_name("Springfield")
        .set_buyers_postal_trade_address_country_code(CountryCode::UnitedStates)
        .set_buyers_order_specified_document("PO-2024-001")
        .set_buyer_contact(TradeContact {
            person_name: Some("John Buyer"),
            department_name: None,
            telephone: Some("+1 555 0100"),
            email: Some("accounts.payable@buyer.example"),
        })
        .set_invoice_currency_code(CurrencyCode::Euro)
        .set_invoice_notes(vec![
            "EN 16931 example invoice.",
            "Please quote invoice number when making payment.",
        ]);

    let sum_net = 144.0;
    let tax = 19.0;
    let sum_gross = sum_net + tax;
    let customer_paid_already = 50.0;

    invoice_builder
        .set_occurrence_date(chrono::NaiveDate::from_ymd_opt(2024, 8, 10).unwrap())
        .set_monetary_summation_line_total_amount(sum_net)
        .set_monetary_summation_charge_total_amount(0.0)
        .set_monetary_summation_allowance_total_amount(0.0)
        .set_monetary_summation_tax_basis_total_amount(sum_net)
        .set_monetary_summation_tax_total_amount(tax)
        .set_monetary_summation_grand_total_amount(sum_gross)
        .set_monetary_summation_total_prepaid_amount(customer_paid_already)
        .set_monetary_summation_due_payable_amount(sum_gross - customer_paid_already)
        .set_specified_trade_payment_terms_due_date(
            chrono::NaiveDate::from_ymd_opt(2024, 9, 9).unwrap(),
        )
        .set_specified_trade_settlement_payment_means_type_code("58")
        .set_specified_trade_settlement_payment_means_information("Payment by SEPA credit transfer")
        .set_payee_ibanid("DE02120300000000202051")
        .set_payee_account_name("Seller Corp.")
        .set_project(ProjectReference {
            id: "PROJECT-2024-42",
            name: "Customer Portal",
        })
        .set_seller_order_reference("SO-2024-777")
        .set_receiving_advice_reference("GR-2024-123")
        .set_tax_point(zugferd::TaxPoint::DateCode("5"));

    invoice_builder
        .add_applicable_trade_tax(ApplicableTradeTax {
            tax_point: None,
            basis_amount: Some(100.0),
            calculated_amount: Some(19.0),
            rate_applicable_percent: Some(19.0),
            category_code: VATCategoryCode::StandardRate,
            ..Default::default()
        })
        .add_applicable_trade_tax(ApplicableTradeTax {
            tax_point: None,
            basis_amount: Some(44.0),
            calculated_amount: Some(0.0),
            rate_applicable_percent: Some(0.0),
            category_code: VATCategoryCode::ExemptFromTax,
            exemption_reason: Some("Tax-exempt service"),
            ..Default::default()
        });

    invoice_builder.add_supply_chain_trade_line_item(IncludedSupplyChainTradeLineItem {
        associated_document_line_document: AssociatedDocumentLineDocument {
            line_id: "1",
            included_note: None,
        },
        specified_trade_product: SpecifiedTradeProduct {
            seller_assigned_id: Some("CONSULT-100"),
            buyer_assigned_id: None,
            characteristics: Vec::new(),
            classifications: Vec::new(),
            origin_country: None,
            global_id: Some(GlobalID {
                value: "1234567890123",
                scheme_id: IdentifierSchemeCode::GTIN,
            }),
            name: "Consulting package",
            description: Some("Implementation and integration consulting"),
        },
        specified_line_trade_agreement: SpecifiedLineTradeAgreement {
            buyer_order_line_id: Some("PO-LINE-1"),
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
    });

    invoice_builder.add_supply_chain_trade_line_item(IncludedSupplyChainTradeLineItem {
        associated_document_line_document: AssociatedDocumentLineDocument {
            line_id: "2",
            included_note: None,
        },
        specified_trade_product: SpecifiedTradeProduct {
            seller_assigned_id: Some("SUPPORT-044"),
            buyer_assigned_id: None,
            characteristics: Vec::new(),
            classifications: Vec::new(),
            origin_country: None,
            global_id: Some(GlobalID {
                value: "2546585465423",
                scheme_id: IdentifierSchemeCode::GTIN,
            }),
            name: "Tax-exempt support",
            description: Some("Monthly support service"),
        },
        specified_line_trade_agreement: SpecifiedLineTradeAgreement {
            buyer_order_line_id: Some("PO-LINE-2"),
            gross_price_product_trade_price: None,
            net_price_product_trade_price: NetPriceProductTradePrice { charge_amount: 1.0 },
        },
        specified_line_trade_delivery: SpecifiedLineTradeDelivery {
            billed_quantity: BilledQuantity {
                value: 44.0,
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
                category_code: VATCategoryCode::ExemptFromTax,
                basis_amount: None,
                rate_applicable_percent: Some(0.0),
                exemption_reason: None,
                exemption_reason_code: None,
            },
            specified_trade_settlement_line_monetary_summation:
                SpecifiedTradeSettlementLineMonetarySummation {
                    line_total_amount: 44.0,
                },
            specified_trade_allowance_charge: Vec::new(),
        },
    });

    invoice_builder.all_fields_are_set(SpecificationLevel::En16931)?;

    let xml = invoice_builder.to_xml_string(SpecificationLevel::En16931)?;
    let file = "examples/generated_en16931.xml";
    zugferd::components::functions::write_xml_to_file(xml, file, true)?;
    println!("Wrote to {}", file);

    Ok(())
}
