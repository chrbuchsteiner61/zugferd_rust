//! The Basic WL profile: Minimum plus addresses, VAT breakdown and payment
//! data, still without invoice lines.
use zugferd::{
    ApplicableTradeTax, CountryCode, CurrencyCode, InvoiceBuilder, InvoiceTypeCode,
    SpecificationLevel,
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

    //Setting further data, allowed from Basic WL on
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

    invoice_builder.all_fields_are_set(SpecificationLevel::BasicWithoutLines)?;

    //Convert the instance to an actual XML string
    let xml = invoice_builder.to_xml_string(SpecificationLevel::BasicWithoutLines)?;
    let file = "examples/generated_basic_wl.xml";
    zugferd::components::functions::write_xml_to_file(xml, file, true)?;
    println!("Wrote to {}", file);

    Ok(())
}
