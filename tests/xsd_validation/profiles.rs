//! Every field at every profile; see `rework.md`.
//!
//! Tests marked `ignore` describe behaviour that later steps add. Run them with
//! `cargo test --test xsd_validation profiles -- --ignored`.

use super::{date, run_schematron, validate, validate_xsd};
use zugferd::components::enums::allowance_charge_reason_code::AllowanceChargeReasonCode;
use zugferd::components::enums::charge_codes_untdid7161::ChargeCode;
use zugferd::components::enums::identifier_scheme_code::IdentifierSchemeCode;
use zugferd::components::enums::unit_code::UnitCode;
use zugferd::SpecificationLevel::{Basic, BasicWithoutLines as Wl, En16931 as En, Minimum as Min};
use zugferd::*;

const LEVELS: [SpecificationLevel; 4] = [Min, Wl, Basic, En];

fn schema_suffix(level: SpecificationLevel) -> &'static str {
    match level {
        Min => "MINIMUM",
        Wl => "BASICWL",
        Basic => "BASIC",
        _ => "EN16931",
    }
}

/// XSD plus Schematron without any ignored findings. Returns the findings.
fn strict_findings(xml: &str, level: SpecificationLevel) -> Vec<String> {
    match validate_xsd(xml, schema_suffix(level)) {
        Some(schema) => run_schematron(xml, &schema),
        None => Vec::new(),
    }
}

/// The mandatory data of a profile, minus `omit`. Everything else is a [`Field`].
///
/// Also sets what the builder wrongly requires today (buyer order reference,
/// address details, delivery and due date, charge and allowance totals).
fn base(level: SpecificationLevel, omit: &[&str]) -> InvoiceBuilder<'static> {
    let keep = |name: &str| !omit.contains(&name);
    let mut b = InvoiceBuilder::new();
    macro_rules! set {
        ($name:literal, $call:ident($($arg:expr),*)) => {
            if keep($name) {
                b.$call($($arg),*);
            }
        };
    }
    set!(
        "type code",
        set_invoice_type_code(InvoiceTypeCode::CommercialInvoice)
    );
    set!("invoice number", set_invoice_nr("INV-1"));
    set!("issue date", set_date_of_issue(date(2024, 8, 10)));
    set!("currency", set_invoice_currency_code(CurrencyCode::Euro));
    set!("seller name", set_sellers_name("Seller Corp."));
    set!(
        "seller country",
        set_sellers_postal_trade_address_country_code(CountryCode::Germany)
    );
    set!(
        "seller VAT ID",
        set_sellers_specified_tax_registration("DE123456789")
    );
    set!("buyer name", set_buyers_name("Buyer Inc."));
    set!(
        "buyer order reference",
        set_buyers_order_specified_document("ORDER-1")
    );
    set!(
        "tax basis total",
        set_monetary_summation_tax_basis_total_amount(100.0)
    );
    set!("tax total", set_monetary_summation_tax_total_amount(19.0));
    set!(
        "grand total",
        set_monetary_summation_grand_total_amount(119.0)
    );
    set!(
        "due amount",
        set_monetary_summation_due_payable_amount(119.0)
    );
    if level >= Wl {
        set!(
            "street",
            set_sellers_postal_trade_address_line_one("Seller street")
        );
        set!(
            "city",
            set_sellers_postal_trade_address_city_name("Seller city")
        );
        set!(
            "postcode",
            set_sellers_postal_trade_address_postcode_code("11111")
        );
        set!(
            "street",
            set_buyers_postal_trade_address_line_one("Buyer street")
        );
        set!(
            "city",
            set_buyers_postal_trade_address_city_name("Buyer city")
        );
        set!(
            "postcode",
            set_buyers_postal_trade_address_postcode_code("22222")
        );
        set!(
            "buyer country",
            set_buyers_postal_trade_address_country_code(CountryCode::Germany)
        );
        set!("delivery date", set_occurrence_date(date(2024, 7, 6)));
        set!(
            "due date",
            set_specified_trade_payment_terms_due_date(date(2025, 4, 12))
        );
        set!(
            "line total",
            set_monetary_summation_line_total_amount(100.0)
        );
        set!(
            "charge total",
            set_monetary_summation_charge_total_amount(0.0)
        );
        set!(
            "allowance total",
            set_monetary_summation_allowance_total_amount(0.0)
        );
        set!(
            "VAT breakdown",
            add_applicable_trade_tax(ApplicableTradeTax {
                tax_point: None,
                basis_amount: Some(100.0),
                calculated_amount: Some(19.0),
                rate_applicable_percent: Some(19.0),
                ..Default::default()
            })
        );
    }
    b
}

fn base_line() -> IncludedSupplyChainTradeLineItem<'static> {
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
            global_id: None,
            name: "Product",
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
                rate_applicable_percent: Some(19.0),
                ..Default::default()
            },
            specified_trade_allowance_charge: Vec::new(),
            specified_trade_settlement_line_monetary_summation:
                SpecifiedTradeSettlementLineMonetarySummation {
                    line_total_amount: 100.0,
                },
        },
    }
}

/// An invoice under construction. Totals are derived in [`Fixture::finish`].
struct Fixture {
    builder: InvoiceBuilder<'static>,
    line: IncludedSupplyChainTradeLineItem<'static>,
    allowances: f64,
    charges: f64,
    prepaid: f64,
    exempt: bool,
}

impl Fixture {
    fn new(level: SpecificationLevel) -> Self {
        Self {
            builder: base(level, &[]),
            line: base_line(),
            allowances: 0.0,
            charges: 0.0,
            prepaid: 0.0,
            exempt: false,
        }
    }

    fn finish(mut self, level: SpecificationLevel, with_line: bool) -> InvoiceBuilder<'static> {
        let basis = 100.0 - self.allowances + self.charges;
        let tax = if self.exempt { 0.0 } else { basis * 0.19 };
        let b = &mut self.builder;
        if self.allowances != 0.0 || self.charges != 0.0 {
            b.set_monetary_summation_allowance_total_amount(self.allowances)
                .set_monetary_summation_charge_total_amount(self.charges);
        }
        if self.allowances != 0.0 || self.charges != 0.0 || self.exempt || self.prepaid != 0.0 {
            b.set_monetary_summation_tax_basis_total_amount(basis)
                .set_monetary_summation_tax_total_amount(tax)
                .set_monetary_summation_grand_total_amount(basis + tax)
                .set_monetary_summation_due_payable_amount(basis + tax - self.prepaid);
            if level >= Wl {
                b.set_applicable_trade_tax_basis_amount(basis)
                    .set_applicable_trade_tax_calculated_amount(tax);
            }
        }
        if self.exempt {
            let line_tax = &mut self
                .line
                .specified_line_trade_settlement
                .applicable_trade_tax;
            line_tax.category_code = VATCategoryCode::ExemptFromTax;
            line_tax.rate_applicable_percent = Some(0.0);
            b.set_applicable_trade_tax_category_code(VATCategoryCode::ExemptFromTax)
                .set_applicable_trade_tax_rate_applicable_percent(0.0);
        }
        if level >= Basic || with_line {
            b.add_supply_chain_trade_line_item(self.line);
        }
        self.builder
    }
}

struct Field {
    /// EN 16931 business term or group; errors must name it.
    term: &'static str,
    /// First profile that allows the field.
    from: SpecificationLevel,
    /// XML that is present exactly when the field is written.
    marker: &'static str,
    /// Needs an invoice line, even below Basic.
    line: bool,
    /// Part of the fully filled invoice (not if it excludes another field).
    full: bool,
    apply: fn(&mut Fixture),
}

fn field(
    term: &'static str,
    from: SpecificationLevel,
    marker: &'static str,
    apply: fn(&mut Fixture),
) -> Field {
    Field {
        term,
        from,
        marker,
        line: false,
        full: true,
        apply,
    }
}

fn line_field(
    term: &'static str,
    from: SpecificationLevel,
    marker: &'static str,
    apply: fn(&mut Fixture),
) -> Field {
    Field {
        line: true,
        ..field(term, from, marker, apply)
    }
}

fn address(line_one: &'static str) -> PostalTradeAddress<'static> {
    PostalTradeAddress {
        postcode_code: Some("33333"),
        line_one: Some(line_one),
        city_name: Some("Berlin"),
        country_id: CountryCode::Germany,
        ..Default::default()
    }
}

fn header_vat() -> CategoryTradeTax<'static> {
    CategoryTradeTax {
        type_code: "VAT",
        category_code: VATCategoryCode::StandardRate,
        rate_applicable_percent: Some(19.0),
    }
}

/// A payment entry needs a payee account (BR-61, CII-SR-470).
fn payee(f: &mut Fixture) -> &mut InvoiceBuilder<'static> {
    f.builder.set_payee_ibanid("DE02120300000000202051")
}

/// Every setter and every optional line item member.
fn fields() -> Vec<Field> {
    let mut fields = vec![
        // Minimum
        field("BT-23", Min, ">PROCESS-1<", |f| {
            f.builder.set_business_process("PROCESS-1");
        }),
        field("BT-10", Min, ">BUYER-REF<", |f| {
            f.builder.set_buyer_reference("BUYER-REF");
        }),
        field("BT-30", Min, ">SELLER-LEGAL<", |f| {
            f.builder
                .set_sellers_specified_legal_organization("SELLER-LEGAL");
        }),
        field("BT-47", Min, ">BUYER-LEGAL<", |f| {
            f.builder
                .set_buyers_specified_legal_organization("BUYER-LEGAL");
        }),
        // Basic Without Lines
        field("BG-1", Wl, ">Header note<", |f| {
            f.builder.set_invoice_notes(vec!["Header note"]);
        }),
        field("BT-35", Wl, ">Seller street<", |f| {
            f.builder
                .set_sellers_postal_trade_address_line_one("Seller street");
        }),
        field("BT-36", Wl, ">Seller line two<", |f| {
            f.builder
                .set_sellers_postal_trade_address_line_two("Seller line two");
        }),
        field("BT-162", Wl, ">Seller line three<", |f| {
            f.builder
                .set_sellers_postal_trade_address_line_three("Seller line three");
        }),
        field("BT-37", Wl, ">Seller city<", |f| {
            f.builder
                .set_sellers_postal_trade_address_city_name("Seller city");
        }),
        field("BT-38", Wl, ">11111<", |f| {
            f.builder
                .set_sellers_postal_trade_address_postcode_code("11111");
        }),
        field("BT-39", Wl, ">Seller region<", |f| {
            f.builder.set_seller_region("Seller region");
        }),
        field("BT-50", Wl, ">Buyer street<", |f| {
            f.builder
                .set_buyers_postal_trade_address_line_one("Buyer street");
        }),
        field("BT-51", Wl, ">Buyer line two<", |f| {
            f.builder
                .set_buyers_postal_trade_address_line_two("Buyer line two");
        }),
        field("BT-163", Wl, ">Buyer line three<", |f| {
            f.builder
                .set_buyers_postal_trade_address_line_three("Buyer line three");
        }),
        field("BT-52", Wl, ">Buyer city<", |f| {
            f.builder
                .set_buyers_postal_trade_address_city_name("Buyer city");
        }),
        field("BT-53", Wl, ">22222<", |f| {
            f.builder
                .set_buyers_postal_trade_address_postcode_code("22222");
        }),
        field("BT-54", Wl, ">Buyer region<", |f| {
            f.builder.set_buyer_region("Buyer region");
        }),
        // The buyer address as a whole: only its country is set.
        field("BT-55", Wl, "<ram:CountryID>", |f| {
            f.builder
                .set_buyers_postal_trade_address_country_code(CountryCode::Germany);
        }),
        field("BT-28", Wl, ">Seller trading<", |f| {
            f.builder
                .set_seller_trade_party_trading_business_name("Seller trading");
        }),
        field("BG-11", Wl, ">Representative<", |f| {
            f.builder.set_tax_representative(TaxRepresentative {
                name: "Representative",
                vat_id: "DE222222222",
                address: address("Rep street"),
            });
        }),
        field("BG-15", Wl, ">Ship street<", |f| {
            f.builder.set_ship_to(ShipTo {
                address: address("Ship street"),
            });
        }),
        field("BT-72", Wl, "<ram:ActualDeliverySupplyChainEvent>", |f| {
            f.builder.set_occurrence_date(date(2024, 7, 6));
        }),
        field("BG-14", Wl, ">20240601<", |f| {
            f.builder
                .set_invoice_period(Some(date(2024, 6, 1)), Some(date(2024, 6, 30)));
        }),
        field("BT-6", Wl, "<ram:TaxCurrencyCode>CHF<", |f| {
            f.builder
                .set_accounting_currency_tax(TaxTotalAmount::new(CurrencyCode::SwissFranc, 18.0));
        }),
        Field {
            full: false,
            ..field("BT-8", Wl, "<ram:DueDateTypeCode>5<", |f| {
                f.builder.set_tax_point(TaxPoint::DateCode("5"));
            })
        },
        field("BT-81", Wl, "<ram:TypeCode>58<", |f| {
            payee(f).set_specified_trade_settlement_payment_means_type_code("58");
        }),
        field("BT-91", Wl, ">DE89370400440532013000<", |f| {
            payee(f).set_payer_financial_account_ibanid("DE89370400440532013000");
        }),
        field("BT-84", Wl, ">DE02120300000000202051<", |f| {
            f.builder.set_payee_ibanid("DE02120300000000202051");
        }),
        // Excludes the IBAN (CII-SR-470).
        Field {
            full: false,
            ..field("BT-84", Wl, ">PROPRIETARY-1<", |f| {
                f.builder
                    .set_payee_financial_account_proprietary_id("PROPRIETARY-1");
            })
        },
        field("BT-9", Wl, "<ram:DueDateDateTime>", |f| {
            f.builder
                .set_specified_trade_payment_terms_due_date(date(2025, 4, 12));
        }),
        field("BT-20", Wl, ">Payment terms<", |f| {
            f.builder
                .set_specified_trade_payment_terms_description("Payment terms");
        }),
        field("BT-90", Wl, ">DE98ZZZ09999999999<", |f| {
            f.builder.set_creditor_reference_id("DE98ZZZ09999999999");
        }),
        field("BT-48", Wl, ">DE987654321<", |f| {
            f.builder
                .set_buyers_specified_tax_registration("DE987654321");
        }),
        field("BG-3", Wl, ">RE-PRECEDING-1<", |f| {
            f.builder.set_preceding_invoice(
                "RE-PRECEDING-1",
                chrono::NaiveDate::from_ymd_opt(2025, 5, 2).unwrap(),
            );
        }),
        field("BT-89", Wl, ">MANDATE-1<", |f| {
            f.builder
                .set_specified_trade_payment_terms_direct_debit_mandate_id("MANDATE-1");
        }),
        field("BG-20", Wl, ">Document discount<", |f| {
            f.allowances = 5.0;
            f.builder
                .add_specified_trade_allowance_charge(SpecifiedTradeAllowanceCharge {
                    charge_indicator: ChargeIndicator { indicator: false },
                    calculation_percent: None,
                    basis_amount: None,
                    actual_amount: 5.0,
                    reason_code: Some(TradeAllowanceChargeReasonCode::Allowance(
                        AllowanceChargeReasonCode::Discount,
                    )),
                    reason: Some("Document discount"),
                    category_trade_tax: header_vat(),
                });
        }),
        field("BG-21", Wl, ">Document charge<", |f| {
            f.charges = 5.0;
            f.builder
                .add_specified_trade_allowance_charge(SpecifiedTradeAllowanceCharge {
                    charge_indicator: ChargeIndicator { indicator: true },
                    calculation_percent: None,
                    basis_amount: None,
                    actual_amount: 5.0,
                    reason_code: Some(TradeAllowanceChargeReasonCode::Charge(
                        ChargeCode::Advertising,
                    )),
                    reason: Some("Document charge"),
                    category_trade_tax: header_vat(),
                });
        }),
        field("BT-106", Wl, "<ram:LineTotalAmount>", |f| {
            f.builder.set_monetary_summation_line_total_amount(100.0);
        }),
        field("BT-108", Wl, "<ram:ChargeTotalAmount>", |f| {
            f.builder.set_monetary_summation_charge_total_amount(0.0);
        }),
        field("BT-107", Wl, "<ram:AllowanceTotalAmount>", |f| {
            f.builder.set_monetary_summation_allowance_total_amount(0.0);
        }),
        field("BT-113", Wl, "<ram:TotalPrepaidAmount>", |f| {
            f.prepaid = 10.0;
            f.builder.set_monetary_summation_total_prepaid_amount(10.0);
        }),
        Field {
            full: false,
            ..field("BT-120", Wl, ">Exempt service<", |f| {
                f.exempt = true;
                f.builder
                    .set_applicable_trade_tax_exemption_reason("Exempt service");
            })
        },
        Field {
            full: false,
            ..field("BT-121", Wl, ">VATEX-EU-132<", |f| {
                f.exempt = true;
                f.builder
                    .set_applicable_trade_tax_exemption_reason_code("VATEX-EU-132");
            })
        },
        // Basic
        line_field(
            "BG-25",
            Basic,
            "<ram:IncludedSupplyChainTradeLineItem>",
            |_| {},
        ),
        line_field("BT-127", Basic, ">Line note<", |f| {
            f.line.associated_document_line_document.included_note = Some("Line note");
        }),
        line_field("BT-157", Basic, ">4012345678901<", |f| {
            f.line.specified_trade_product.global_id =
                Some(GlobalID::new(IdentifierSchemeCode::GTIN, "4012345678901"));
        }),
        line_field("BT-148", Basic, "<ram:GrossPriceProductTradePrice>", |f| {
            f.line
                .specified_line_trade_agreement
                .gross_price_product_trade_price = Some(GrossPriceProductTradePrice {
                charge_amount: 100.0,
            });
        }),
        line_field("BG-26", Basic, ">20240701<", |f| {
            f.line.specified_line_trade_settlement.billing_period = Some(BillingSpecifiedPeriod {
                start: Some(date(2024, 7, 1)),
                end: Some(date(2024, 7, 31)),
            });
        }),
        line_field("BG-27", Basic, ">Line discount<", |f| {
            f.line
                .specified_line_trade_settlement
                .specified_trade_allowance_charge
                .push(SpecifiedLineTradeAllowanceCharge {
                    charge_indicator: ChargeIndicator { indicator: false },
                    calculation_percent: None,
                    basis_amount: None,
                    actual_amount: 1.0,
                    reason_code: Some(TradeAllowanceChargeReasonCode::Allowance(
                        AllowanceChargeReasonCode::Discount,
                    )),
                    reason: Some("Line discount"),
                });
        }),
        line_field("BG-28", Basic, ">Line charge<", |f| {
            f.line
                .specified_line_trade_settlement
                .specified_trade_allowance_charge
                .push(SpecifiedLineTradeAllowanceCharge {
                    charge_indicator: ChargeIndicator { indicator: true },
                    calculation_percent: None,
                    basis_amount: None,
                    actual_amount: 1.0,
                    reason_code: None,
                    reason: Some("Line charge"),
                });
        }),
        // EN 16931
        field("BT-45", En, ">Buyer trading<", |f| {
            f.builder
                .set_buyer_trade_party_trading_business_name("Buyer trading");
        }),
        field("BT-33", En, ">Seller description<", |f| {
            f.builder.set_sellers_description("Seller description");
        }),
        field("BT-41", En, ">Seller person<", |f| {
            f.builder
                .set_sellers_definedtrade_contact_person_name("Seller person");
        }),
        Field {
            full: false,
            ..field("BT-41", En, ">Seller department<", |f| {
                f.builder
                    .set_sellers_definedtrade_contact_department_name("Seller department");
            })
        },
        field("BT-42", En, ">+49 1<", |f| {
            f.builder
                .set_sellers_definedtrade_contact_complete_number("+49 1");
        }),
        field("BT-43", En, ">seller@example.org<", |f| {
            f.builder
                .set_sellers_definedtrade_contact_email("seller@example.org");
        }),
        Field {
            full: false,
            ..field("BT-56", En, ">Buyer person<", |f| {
                f.builder
                    .set_buyers_definedtrade_contact_person_name("Buyer person");
            })
        },
        field("BT-56", En, ">Buyer department<", |f| {
            f.builder
                .set_buyers_definedtrade_contact_department_name("Buyer department");
        }),
        field("BT-57", En, ">+49 2<", |f| {
            f.builder
                .set_buyers_definedtrade_contact_complete_number("+49 2");
        }),
        field("BT-58", En, ">buyer@example.org<", |f| {
            f.builder
                .set_buyers_definedtrade_contact_email("buyer@example.org");
        }),
        field("BT-14", En, ">SALES-1<", |f| {
            f.builder.set_seller_order_reference("SALES-1");
        }),
        field("BT-17", En, ">TENDER-1<", |f| {
            f.builder.set_tender_reference("TENDER-1");
        }),
        field("BT-18", En, ">OBJECT-1<", |f| {
            f.builder.set_object_reference(ObjectReference {
                id: "OBJECT-1",
                scheme_id: Some("ABT"),
            });
        }),
        field("BG-24", En, ">DOC-1<", |f| {
            f.builder.add_supporting_document(SupportingDocument {
                id: "DOC-1",
                description: Some("Attachment"),
                uri: Some("https://example.org/doc"),
                attachment: Some(DocumentAttachment {
                    content: b"hello",
                    mime_code: "text/csv",
                    filename: "doc.csv",
                }),
            });
        }),
        field("BT-11", En, ">PROJECT-1<", |f| {
            f.builder.set_project(ProjectReference {
                id: "PROJECT-1",
                name: "Project",
            });
        }),
        field("BT-15", En, ">RECEIPT-1<", |f| {
            f.builder.set_receiving_advice_reference("RECEIPT-1");
        }),
        field("BT-7", En, "<ram:TaxPointDate>", |f| {
            f.builder.set_tax_point(TaxPoint::Date(date(2024, 8, 1)));
        }),
        field("BT-82", En, ">Payment info<", |f| {
            payee(f).set_specified_trade_settlement_payment_means_information("Payment info");
        }),
        field("BT-87", En, ">CARD-1<", |f| {
            payee(f).set_financial_card_id("CARD-1");
        }),
        field("BG-18", En, ">Card holder<", |f| {
            payee(f)
                .set_financial_card_id("CARD-1")
                .set_financial_cardholder_name("Card holder");
        }),
        field("BT-85", En, ">Account name<", |f| {
            payee(f).set_payee_account_name("Account name");
        }),
        field("BT-86", En, ">COBADEFFXXX<", |f| {
            payee(f).set_payee_financial_institution_bic_id("COBADEFFXXX");
        }),
        line_field("BT-155", En, ">SELLER-ITEM<", |f| {
            f.line.specified_trade_product.seller_assigned_id = Some("SELLER-ITEM");
        }),
        line_field("BT-156", En, ">BUYER-ITEM<", |f| {
            f.line.specified_trade_product.buyer_assigned_id = Some("BUYER-ITEM");
        }),
        line_field("BT-154", En, ">Item description<", |f| {
            f.line.specified_trade_product.description = Some("Item description");
        }),
        line_field("BG-32", En, ">Colour<", |f| {
            f.line
                .specified_trade_product
                .characteristics
                .push(ProductCharacteristic {
                    name: "Colour",
                    value: "Blue",
                });
        }),
        line_field("BT-158", En, ">CLASS-1<", |f| {
            f.line
                .specified_trade_product
                .classifications
                .push(ProductClassification {
                    code: "CLASS-1",
                    list_id: "STI",
                    list_version_id: None,
                });
        }),
        line_field("BT-159", En, "<ram:OriginTradeCountry>", |f| {
            f.line.specified_trade_product.origin_country = Some(CountryCode::France);
        }),
        line_field("BT-132", En, ">ORDER-LINE<", |f| {
            f.line.specified_line_trade_agreement.buyer_order_line_id = Some("ORDER-LINE");
        }),
        line_field("BT-128", En, ">LINE-OBJECT<", |f| {
            f.line.specified_line_trade_settlement.object_reference = Some(ObjectReference {
                id: "LINE-OBJECT",
                scheme_id: Some("ABT"),
            });
        }),
        line_field("BT-133", En, ">ACCOUNT-1<", |f| {
            f.line
                .specified_line_trade_settlement
                .buyer_accounting_reference = Some("ACCOUNT-1");
        }),
    ];
    // Prepaid last: the due amount depends on the other totals.
    fields.sort_by_key(|f| f.term == "BT-113");
    fields
}

impl Field {
    fn is_written(&self, xml: &str) -> bool {
        // Look only where the field belongs; the same element occurs elsewhere.
        let section = match self.term {
            "BT-55" => "ram:BuyerTradeParty",
            "BT-106" => "ram:SpecifiedTradeSettlementHeaderMonetarySummation",
            _ => return xml.contains(self.marker),
        };
        xml.split_once(&format!("<{section}>"))
            .and_then(|(_, rest)| rest.split_once(&format!("</{section}>")))
            .is_some_and(|(inside, _)| inside.contains(self.marker))
    }
}

fn build(
    mut builder: InvoiceBuilder<'static>,
    level: SpecificationLevel,
) -> Result<String, String> {
    builder.build(level)?.to_xml_string()
}

fn full_invoice(level: SpecificationLevel, drop: bool) -> Result<String, String> {
    let mut fixture = Fixture::new(level);
    fields()
        .iter()
        .filter(|f| f.full)
        .for_each(|f| (f.apply)(&mut fixture));
    let mut builder = fixture.finish(level, true);
    builder.set_build_config(BuildConfig {
        silently_drop_fields_below_profile: drop,
    });
    build(builder, level)
}

fn report(failures: Vec<String>) {
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Safety net for merging the models: the XML of a fully filled invoice must not
/// change by accident. Run with `UPDATE_SNAPSHOT=1` to accept a change.
#[test]
fn full_en16931_invoice_matches_snapshot() {
    let xml = full_invoice(En, false).expect("invoice should build");
    validate(&xml, "EN16931");
    let actual = xml.replace("><", ">\n<") + "\n";
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/snapshots/en16931_full.xml"
    );
    if std::env::var_os("UPDATE_SNAPSHOT").is_some() {
        std::fs::write(path, &actual).unwrap();
    }
    let expected = std::fs::read_to_string(path).expect("snapshot is missing");
    assert_eq!(actual, expected);
}

#[test]
fn each_field_is_written_from_its_profile_and_rejected_below() {
    let mut failures = Vec::new();
    for field in fields() {
        for level in LEVELS {
            let mut fixture = Fixture::new(level);
            (field.apply)(&mut fixture);
            let result = build(fixture.finish(level, field.line), level);
            let name = format!("{} {:?} at {level:?}", field.term, field.marker);
            match result {
                Ok(xml) if level >= field.from => {
                    if !field.is_written(&xml) {
                        failures.push(format!("{name}: not written"));
                    } else if level == field.from {
                        for finding in strict_findings(&xml, level) {
                            failures.push(format!("{name}: {finding}"));
                        }
                    }
                }
                Ok(_) => failures.push(format!("{name}: accepted")),
                Err(e) if level >= field.from => failures.push(format!("{name}: {e}")),
                Err(e) if !e.contains(field.term) => {
                    failures.push(format!("{name}: error does not name it: {e}"))
                }
                Err(_) => {}
            }
        }
    }
    report(failures);
}

#[test]
fn drop_mode_writes_exactly_the_fields_of_the_profile() {
    let mut failures = Vec::new();
    for level in LEVELS {
        let xml = match full_invoice(level, true) {
            Ok(xml) => xml,
            Err(e) => {
                failures.push(format!("{level:?}: {e}"));
                continue;
            }
        };
        for field in fields().iter().filter(|f| f.full) {
            if field.is_written(&xml) != (level >= field.from) {
                failures.push(format!(
                    "{} {:?} at {level:?}: wrongly {}",
                    field.term,
                    field.marker,
                    if level >= field.from {
                        "missing"
                    } else {
                        "written"
                    }
                ));
            }
        }
        for finding in strict_findings(&xml, level) {
            failures.push(format!("{level:?}: {finding}"));
        }
    }
    report(failures);
}

#[test]
fn line_vat_amounts_are_not_allowed_in_any_profile() {
    for drop in [false, true] {
        let mut fixture = Fixture::new(En);
        let tax = &mut fixture
            .line
            .specified_line_trade_settlement
            .applicable_trade_tax;
        tax.basis_amount = Some(100.0);
        tax.calculated_amount = Some(19.0);
        let mut builder = fixture.finish(En, true);
        builder.set_build_config(BuildConfig {
            silently_drop_fields_below_profile: drop,
        });
        match build(builder, En) {
            Ok(xml) => {
                assert!(drop, "accepted in strict mode");
                assert_eq!(strict_findings(&xml, En), Vec::<String>::new());
            }
            Err(e) => assert!(!drop, "rejected in drop mode: {e}"),
        }
    }
}

#[test]
fn missing_required_data_is_an_error() {
    let mut failures = Vec::new();
    // (what to omit, first profile that requires it)
    let required: [(&[&str], SpecificationLevel); 15] = [
        (&["invoice number"], Min),
        (&["type code"], Min),
        (&["issue date"], Min),
        (&["currency"], Min),
        (&["seller name"], Min),
        (&["buyer name"], Min),
        (&["seller country"], Min),
        (&["tax basis total"], Min),
        (&["tax total"], Min),
        (&["grand total"], Min),
        (&["due amount"], Min),
        (&["seller VAT ID"], Min), // no other seller identifier is set
        (&["buyer country"], Wl),
        (&["line total"], Wl),
        (&["VAT breakdown"], Wl),
    ];
    for level in LEVELS {
        for (omit, from) in required {
            if level < from {
                continue;
            }
            let mut builder = base(level, omit);
            if level >= Basic {
                builder.add_supply_chain_trade_line_item(base_line());
            }
            for drop in [false, true] {
                builder.set_build_config(BuildConfig {
                    silently_drop_fields_below_profile: drop,
                });
                if build(builder.clone(), level).is_ok() {
                    failures.push(format!("{omit:?} at {level:?} (drop: {drop}): accepted"));
                }
            }
        }
        // A credit transfer needs a payee account (BR-61).
        if level >= Wl {
            let mut builder = base(level, &[]);
            builder.set_specified_trade_settlement_payment_means_type_code("58");
            if level >= Basic {
                builder.add_supply_chain_trade_line_item(base_line());
            }
            if build(builder, level).is_ok() {
                failures.push(format!("payee account at {level:?}: accepted without one"));
            }
        }
        // Document allowances and charges need their total (BR-CO-11, -12).
        if level >= Wl {
            for (indicator, omit, term) in [
                (false, "allowance total", "(BT-107) not set"),
                (true, "charge total", "(BT-108) not set"),
            ] {
                let mut builder = base(level, &[omit]);
                builder.add_specified_trade_allowance_charge(SpecifiedTradeAllowanceCharge {
                    charge_indicator: ChargeIndicator { indicator },
                    calculation_percent: None,
                    basis_amount: None,
                    actual_amount: 5.0,
                    reason_code: None,
                    reason: Some("Reason"),
                    category_trade_tax: header_vat(),
                });
                if level >= Basic {
                    builder.add_supply_chain_trade_line_item(base_line());
                }
                if !build(builder, level).is_err_and(|error| error.contains(term)) {
                    failures.push(format!("{omit} at {level:?}: not required"));
                }
            }
        }
        if level >= Basic && build(base(level, &[]), level).is_ok() {
            failures.push(format!("lines at {level:?}: accepted without any"));
        }
    }
    report(failures);
}

#[test]
fn optional_data_may_be_omitted() {
    let mut failures = Vec::new();
    let optional = [
        "buyer order reference",
        "street",
        "city",
        "postcode",
        "delivery date",
        "due date",
        "charge total",
        "allowance total",
        // Replaced by the legal organization as the seller identifier.
        "seller VAT ID",
    ];
    for level in LEVELS {
        for omit in optional {
            let mut builder = base(level, &[omit]);
            if omit == "seller VAT ID" {
                // A standard rated line needs a tax registration (BR-S-02).
                if level >= Wl {
                    continue;
                }
                builder.set_sellers_specified_legal_organization("SELLER-LEGAL");
            }
            if level >= Basic {
                builder.add_supply_chain_trade_line_item(base_line());
            }
            match build(builder, level) {
                Ok(xml) => {
                    for finding in strict_findings(&xml, level) {
                        // The XSD requires the delivery element, so without any
                        // delivery data it is empty; Basic and EN 16931 warn.
                        if omit == "delivery date"
                            && finding.starts_with("[PEPPOL-EN16931-R008]")
                            && finding.ends_with("ApplicableHeaderTradeDelivery)")
                        {
                            continue;
                        }
                        failures.push(format!("without {omit} at {level:?}: {finding}"));
                    }
                }
                Err(e) => failures.push(format!("without {omit} at {level:?}: {e}")),
            }
        }
    }
    report(failures);
}
