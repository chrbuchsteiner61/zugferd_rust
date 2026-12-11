use zugferd::components::enums::unit_code::UnitCode;
use zugferd::{
    ApplicableTradeTax, BilledQuantity, BuildConfig, CountryCode, CurrencyCode, InvoiceBuilder,
    InvoiceTypeCode, NetPriceProductTradePrice, SpecificationLevel,
    SpecifiedTradeSettlementLineMonetarySummation,
};
// For Basic specification
use zugferd::{
    components::enums::identifier_scheme_code::IdentifierSchemeCode,
    AssociatedDocumentLineDocument, GlobalID, IncludedSupplyChainTradeLineItem,
    SpecifiedLineTradeAgreement, SpecifiedLineTradeDelivery, SpecifiedLineTradeSettlement,
    SpecifiedTradeProduct,
};

fn main() -> Result<(), String> {
    //Initialize and pass first data
    let mut invoice_builder = InvoiceBuilder::new();

    invoice_builder
        .set_business_process("process1")
        .set_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
        .set_invoice_nr("INV-123456")
        .set_date_of_issue(chrono::NaiveDate::from_ymd_opt(2024, 8, 10).unwrap())
        .set_buyer_reference("BR-7890")
        .set_sellers_name("Seller Corp.")
        .set_sellers_specified_legal_organization("LegalOrg-001")
        .set_sellers_postal_trade_address_country_code(CountryCode::Germany)
        .set_sellers_specified_tax_registration("DE123456789")
        .set_buyers_name("Buyer Inc.")
        .set_buyers_specified_legal_organization("LegalOrg-002")
        .set_buyers_order_specified_document("OD-2024-001")
        .set_invoice_currency_code(CurrencyCode::Euro);

    // You can check if all the fields for your desired specification level are set:
    match invoice_builder.all_fields_are_set(SpecificationLevel::Minimum) {
        Ok(_) => {
            //Carry on
            println!("All fields are set.");
        }
        Err(e) => {
            //Check what is missing
            println!("I want this: {}", e);
        }
    }

    //Do your computations
    let sum_net: f64 = 144.0;
    let tax: f64 = 100.0 * 19.0 / 100.0;
    let sum_gross: f64 = sum_net + tax;
    let customer_paid_already: f64 = 50.0;

    invoice_builder
        .set_monetary_summation_tax_basis_total_amount(sum_net)
        .set_monetary_summation_tax_total_amount(tax)
        .set_monetary_summation_grand_total_amount(sum_gross)
        .set_monetary_summation_due_payable_amount(sum_gross - customer_paid_already);

    //You can check again
    match invoice_builder.all_fields_are_set(SpecificationLevel::Minimum) {
        Ok(_) => {
            //Carry on
            println!("All fields are set.");
        }
        Err(e) => {
            //Check what is missing
            println!("I want this: {}", e);
            return Err(e);
        }
    }

    //Setting further data
    //Basic WL
    invoice_builder.set_monetary_summation_total_prepaid_amount(customer_paid_already);
    invoice_builder.set_invoice_notes(vec!["Note 1", "Very important note 2"]);

    invoice_builder
        .set_sellers_postal_trade_address_line_one("Best street")
        .set_sellers_postal_trade_address_line_two("Building 3")
        .set_sellers_postal_trade_address_line_three("Ap. 18")
        .set_sellers_postal_trade_address_postcode_code("66666")
        .set_sellers_postal_trade_address_city_name("Hometown");

    invoice_builder
        .set_buyers_postal_trade_address_line_one("Main street")
        .set_buyers_postal_trade_address_line_two("Near pizzeria")
        .set_buyers_postal_trade_address_postcode_code("777777")
        .set_buyers_postal_trade_address_city_name("Springfield")
        .set_buyers_postal_trade_address_country_code(CountryCode::UnitedStates);

    invoice_builder.set_occurrence_date(chrono::NaiveDate::from_ymd_opt(2024, 7, 6).unwrap());

    //One entry per VAT category in use
    invoice_builder
        .add_applicable_trade_tax(ApplicableTradeTax {
            tax_point: None,
            basis_amount: Some(100.0),
            calculated_amount: Some(19.0),
            rate_applicable_percent: Some(19.0),
            category_code: zugferd::VATCategoryCode::StandardRate,
            ..Default::default()
        })
        .add_applicable_trade_tax(ApplicableTradeTax {
            tax_point: None,
            basis_amount: Some(44.0),
            calculated_amount: Some(0.0),
            rate_applicable_percent: Some(0.0),
            category_code: zugferd::VATCategoryCode::ExemptFromTax,
            exemption_reason: Some("Tax-exempt service"),
            ..Default::default()
        });

    invoice_builder.set_specified_trade_payment_terms_due_date(
        chrono::NaiveDate::from_ymd_opt(2025, 4, 12).unwrap(),
    );

    invoice_builder
        .set_monetary_summation_line_total_amount(sum_net)
        .set_monetary_summation_charge_total_amount(0.0)
        .set_monetary_summation_allowance_total_amount(0.0);

    //Going even further with Basic specification
    invoice_builder.add_supply_chain_trade_line_item(IncludedSupplyChainTradeLineItem {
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
                category_code: zugferd::VATCategoryCode::StandardRate,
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
            seller_assigned_id: None,
            buyer_assigned_id: None,
            characteristics: Vec::new(),
            classifications: Vec::new(),
            origin_country: None,
            global_id: Some(GlobalID {
                value: "2546585465423",
                scheme_id: IdentifierSchemeCode::GTIN,
            }),
            name: "Product 2",
            description: None,
        },
        specified_line_trade_agreement: SpecifiedLineTradeAgreement {
            buyer_order_line_id: None,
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
                category_code: zugferd::VATCategoryCode::ExemptFromTax,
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

    // Convert the instance to XML, once per profile. Minimum and Basic WL do not
    // allow all of the data set above, so it is left out for them. Without
    // `silently_drop_fields_below_profile` they would return an error instead.
    for (level, drop_fields, file) in [
        (
            SpecificationLevel::Minimum,
            true,
            "examples/generated_minimum.xml",
        ),
        (
            SpecificationLevel::BasicWithoutLines,
            true,
            "examples/generated_basic_wl.xml",
        ),
        (
            SpecificationLevel::Basic,
            false,
            "examples/generated_basic.xml",
        ),
    ] {
        invoice_builder.set_build_config(BuildConfig {
            silently_drop_fields_below_profile: drop_fields,
        });
        let xml = invoice_builder.clone().to_xml_string(level)?;
        zugferd::components::functions::write_xml_to_file(xml, file, true)?;
    }

    Ok(())
}
