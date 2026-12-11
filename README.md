# Generator of ZUGFeRD XML

## Summary

This crate generates an XML with the ZUGFeRD specification that can be embedded in PDF to generate E-invoice compliant with the EU regulations.

> [!WARNING]
> This crate is pretty much work in progress.

Although you can generate a minimum and basic levels XML, this crate is more of a starting point and an invitation for feedback and collaboration. Breaking changes are not intended, but are not impossible either.

## Installation

Add the crate:

~~~bash
cargo add zugferd
~~~

Import the crate. The snippets below build on each other, in order, inside a
function that returns `Result<(), String>`:

~~~rust
use zugferd::{
    BuildConfig, CountryCode, CurrencyCode, InvoiceBuilder, InvoiceTypeCode, SpecificationLevel,
};
~~~

> [!WARNING]
> Although you can populate data into structs without the invoice builder, at this point I strongly suggest you use it. Breaking changes may occur. Besides, it takes care of conversion from Strings.

Initialize and pass first data:

~~~rust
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
~~~

You can check whether the data is enough for a profile. The totals are still
missing here:

~~~rust
if let Err(e) = invoice_builder.all_fields_are_set(SpecificationLevel::Minimum) {
    println!("I want this: {}", e);
}
~~~

Calculate your data, and pass it to the builder:

~~~rust
let sum_net: f64 = 100.0;
let tax: f64 = sum_net * 19.0 / 100.0;
let sum_gross: f64 = sum_net + tax;

invoice_builder
    .set_monetary_summation_tax_basis_total_amount(sum_net)
    .set_monetary_summation_tax_total_amount(tax)
    .set_monetary_summation_grand_total_amount(sum_gross)
    .set_monetary_summation_due_payable_amount(sum_gross);

invoice_builder.all_fields_are_set(SpecificationLevel::Minimum)?;
~~~

Generate XML. `to_xml_string` consumes the builder, so clone it if you want to
go on using it:

~~~rust
let xml = invoice_builder
    .clone()
    .to_xml_string(SpecificationLevel::Minimum)?;
println!("Generated ZUGFeRD XML: {}", xml);
~~~

## Profiles

Each field is allowed from a certain profile on:

| From | Fields |
|---|---|
| Minimum | document data, seller name, country and VAT ID, legal organization IDs, buyer name and order reference, buyer reference, currency, tax basis, tax, grand total and due amount |
| Basic Without Lines | notes, full addresses (including the whole buyer address), seller trading name, tax representative, ship-to address, delivery date, VAT breakdown, payment means and terms, document allowances and charges, the other totals |
| Basic | invoice lines, line period, line allowances and charges |
| EN 16931 | contacts, seller description, buyer trading name, further references, supporting documents, VAT point date, payment card, account name, BIC, item details |

Setting a field the profile does not allow is an error, which names the field:
`BT-113 prepaid amount (requires BasicWithoutLines or higher)`. If you would
rather have such fields left out of the XML, say so:

~~~rust
invoice_builder.set_build_config(BuildConfig {
    silently_drop_fields_below_profile: true,
});
~~~

Missing required data and invalid values are always errors. Besides the data
above, Basic Without Lines and higher require the buyer country, the line total
and the VAT breakdown, and Basic and higher require at least one invoice line.
The seller needs a VAT ID or a legal organization ID.

## Basic Without Lines

~~~rust
invoice_builder.set_build_config(BuildConfig::default());

let paid_already: f64 = 50.0;

invoice_builder
    .set_sellers_postal_trade_address_line_one("Best street")
    .set_sellers_postal_trade_address_postcode_code("66666")
    .set_sellers_postal_trade_address_city_name("Hometown")
    .set_buyers_postal_trade_address_line_one("Main street")
    .set_buyers_postal_trade_address_postcode_code("77777")
    .set_buyers_postal_trade_address_city_name("Springfield")
    .set_buyers_postal_trade_address_country_code(CountryCode::Germany)
    .set_occurrence_date(chrono::NaiveDate::from_ymd_opt(2024, 8, 9).unwrap())
    .set_specified_trade_payment_terms_due_date(
        chrono::NaiveDate::from_ymd_opt(2024, 9, 9).unwrap(),
    )
    .set_applicable_trade_tax_basis_amount(sum_net)
    .set_applicable_trade_tax_calculated_amount(tax)
    .set_applicable_trade_tax_rate_applicable_percent(19.0)
    .set_monetary_summation_line_total_amount(sum_net)
    .set_monetary_summation_total_prepaid_amount(paid_already)
    .set_monetary_summation_due_payable_amount(sum_gross - paid_already);

let xml = invoice_builder
    .clone()
    .to_xml_string(SpecificationLevel::BasicWithoutLines)?;
~~~

## Basic: invoice lines

Data about a single line (item IDs, classifications, characteristics, origin,
billing period, references) is part of the line item:

~~~rust
use zugferd::components::enums::unit_code::UnitCode;
use zugferd::{
    ApplicableTradeTax, AssociatedDocumentLineDocument, BilledQuantity,
    IncludedSupplyChainTradeLineItem, NetPriceProductTradePrice, SpecifiedLineTradeAgreement,
    SpecifiedLineTradeDelivery, SpecifiedLineTradeSettlement, SpecifiedTradeProduct,
    SpecifiedTradeSettlementLineMonetarySummation, VATCategoryCode,
};

invoice_builder.add_supply_chain_trade_line_item(IncludedSupplyChainTradeLineItem {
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
        // VAT amounts and exemption reasons belong in the VAT breakdown.
        applicable_trade_tax: ApplicableTradeTax {
            category_code: VATCategoryCode::StandardRate,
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
});

let xml = invoice_builder
    .clone()
    .to_xml_string(SpecificationLevel::Basic)?;
~~~

## EN 16931

~~~rust
use zugferd::{ProjectReference, TaxPoint};

invoice_builder
    .set_sellers_definedtrade_contact_person_name("Seller contact")
    .set_sellers_definedtrade_contact_email("seller@example.org")
    .set_buyers_definedtrade_contact_email("buyer@example.org")
    .set_project(ProjectReference {
        id: "P-123",
        name: "Project",
    })
    .set_tax_point(TaxPoint::DateCode("5"));

let xml = invoice_builder
    .clone()
    .to_xml_string(SpecificationLevel::En16931)?;
~~~

XRechnung accepts the same fields, but its own rules are not implemented yet.

The contact setters update the existing seller and buyer trade contacts;
`set_seller_contact` and `set_buyer_contact` also update those same contacts,
changing only fields supplied as `Some`. Attachments take bytes and are encoded
as base64.

## Allowances, charges and exemptions

Document-level allowances and charges are added with
`InvoiceBuilder::add_specified_trade_allowance_charge` (Basic Without Lines and
higher). Line-level ones belong in
`SpecifiedLineTradeSettlement::specified_trade_allowance_charge` (Basic and
higher). Both need a reason or a reason code, and document-level ones need their
total (`set_monetary_summation_allowance_total_amount` or
`..._charge_total_amount`).

For the first VAT breakdown, exemption text and code can be set using
`set_applicable_trade_tax_exemption_reason` and
`set_applicable_trade_tax_exemption_reason_code`. Additional breakdowns can
provide these fields through `add_applicable_trade_tax`.

Amounts and totals must be calculated by the caller. The builder checks only part
of the business rules, so validate the XML against the profile's Schematron.

## Upgrading from 0.4

- `AdditionalInvoiceDetails`, `InvoiceLineDetails`, `build_with_details` and
  `set_line_details` are gone. Use the builder setters and the line item structs.
- `PostalAddressDetails` and `TradeAllowanceCharge` are gone; use
  `PostalTradeAddress` and `add_specified_trade_allowance_charge`.
- `reason_code` of allowances and charges is a `TradeAllowanceChargeReasonCode`.
- The line item structs have new fields.
- `SpecifiedLegalOrganization::id` and the buyer's `postal_trade_address` are
  now optional.
- Fields above the profile, and line VAT amounts, are now errors.
- Without a payment means type code the builder assumes a credit transfer, which
  needs the payee account. Use code `59` for direct debit.

For complete programs, see the example for each profile: `minimum_demo`,
`basic_wl_demo`, `basic_demo` and `en16931_demo` in `examples/`.

## Roadmap

- [x] generation of minimum level
- [x] generation of basic level without lines
- [x] generation of basic level
- [x] generation of EN 16931 level
- [ ] generation of extended level
- [ ] validation of all levels
- [ ] parsing of all levels

## Further reading

ZUGFeRD 2.5.2 specification: in [German](https://www.ferd-net.de/publikationen-produkte/publikationen/detailseite/zugferd-252-deutsch) and [English](https://www.ferd-net.de/en/downloads/publications/details/zugferd-252-english)
