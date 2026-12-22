//! Which profile first allows each field, following the ZUGFeRD 2.5.2
//! Schematron. See `rework.md`.
//!
//! Every struct is destructured without `..`, so that a new field does not
//! compile until it has a rule here. A field bound to `_` is allowed in every
//! profile that its parent is allowed in. Keep it that way.

use super::*;
use crate::components::enums::country_code::CountryCode;
use crate::components::enums::specification_level::SpecificationLevel;
use SpecificationLevel::{Basic, BasicWithoutLines as Wl, En16931 as En};

/// A field found in an invoice whose profile does not allow it.
pub(crate) struct Disallowed {
    term: &'static str,
    name: &'static str,
    /// `None`: not allowed in any profile.
    from: Option<SpecificationLevel>,
}

impl std::fmt::Display for Disallowed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.term, self.name)?;
        match self.from {
            Some(level) => write!(f, " (requires {level:?} or higher)"),
            None => write!(f, " (not part of any profile)"),
        }
    }
}

pub(crate) fn error_message(level: SpecificationLevel, found: &[Disallowed]) -> String {
    let mut fields: Vec<String> = found.iter().map(ToString::to_string).collect();
    fields.dedup();
    format!(
        "Not allowed in the {level:?} profile: {}",
        fields.join(", ")
    )
}

struct Gate {
    level: SpecificationLevel,
    found: Vec<Disallowed>,
}

impl Gate {
    fn reject(
        &mut self,
        present: bool,
        from: Option<SpecificationLevel>,
        term: &'static str,
        name: &'static str,
    ) -> bool {
        let rejected = present && from.is_none_or(|from| self.level < from);
        if rejected {
            self.found.push(Disallowed { term, name, from });
        }
        rejected
    }

    fn option<T>(
        &mut self,
        value: &mut Option<T>,
        from: SpecificationLevel,
        term: &'static str,
        name: &'static str,
    ) {
        if self.reject(value.is_some(), Some(from), term, name) {
            *value = None;
        }
    }

    fn list<T>(
        &mut self,
        value: &mut Vec<T>,
        from: SpecificationLevel,
        term: &'static str,
        name: &'static str,
    ) {
        if self.reject(!value.is_empty(), Some(from), term, name) {
            value.clear();
        }
    }

    fn never<T>(&mut self, value: &mut Option<T>, term: &'static str, name: &'static str) {
        if self.reject(value.is_some(), None, term, name) {
            *value = None;
        }
    }
}

/// Removes every field the invoice's profile does not allow, and lists them.
pub(crate) fn restrict(invoice: &mut Invoice<'_>) -> Vec<Disallowed> {
    let Invoice {
        xmlns_xsi: _,
        xmlns_qdt: _,
        xmlns_udt: _,
        xmlns_rsm: _,
        xmlns_ram: _,
        context,
        document,
        supply_chain_trade_transaction,
    } = invoice;
    let DocumentContext {
        business_process,
        guideline,
    } = context;
    if let Some(BusinessProcess { id: _ }) = business_process {}
    let Guideline { id: level } = guideline;

    let mut gate = Gate {
        level: *level,
        found: Vec::new(),
    };
    restrict_document(&mut gate, document);

    let SupplyChainTradeTransaction {
        included_supply_chain_trade_line_items: lines,
        applicable_header_trade_agreement: agreement,
        applicable_header_trade_delivery: delivery,
        applicable_header_trade_settlement: settlement,
    } = supply_chain_trade_transaction;
    restrict_agreement(&mut gate, agreement);
    restrict_delivery(&mut gate, delivery);
    restrict_settlement(&mut gate, settlement);

    // Line fields first, so that each one is named before the lines are removed.
    for line in lines.iter_mut() {
        restrict_line(&mut gate, line);
    }
    gate.list(lines, Basic, "BG-25", "invoice lines");

    gate.found
}

fn restrict_document(gate: &mut Gate, document: &mut Document<'_>) {
    let Document {
        id: _,
        type_code: _,
        issue_date_time,
        included_note,
    } = document;
    let IssueDateTime {
        date_time_string: _,
    } = issue_date_time;
    for IncludedNote { content: _ } in included_note.iter().flatten() {}

    let has_notes = included_note
        .as_ref()
        .is_some_and(|notes| !notes.is_empty());
    if gate.reject(has_notes, Some(Wl), "BG-1", "invoice notes") {
        *included_note = None;
    }
}

fn restrict_agreement(gate: &mut Gate, agreement: &mut ApplicableHeaderTradeAgreement<'_>) {
    let ApplicableHeaderTradeAgreement {
        buyer_reference: _,
        seller_trade_party,
        buyer_trade_party,
        tax_representative,
        seller_order_reference,
        buyer_order_referenced_document,
        tender_reference,
        object_reference,
        supporting_documents,
        project,
    } = agreement;
    restrict_seller(gate, seller_trade_party);
    restrict_buyer(gate, buyer_trade_party);

    if let Some(BuyerOrderReferencedDocument {
        issuer_assigned_id: _,
    }) = buyer_order_referenced_document
    {}

    gate.option(tax_representative, Wl, "BG-11", "tax representative");
    if let Some(TaxRepresentative {
        name: _,
        vat_id: _,
        address,
    }) = tax_representative
    {
        allowed_with_parent(address);
    }

    gate.option(
        seller_order_reference,
        En,
        "BT-14",
        "seller order reference",
    );
    gate.option(tender_reference, En, "BT-17", "tender reference");

    gate.option(object_reference, En, "BT-18", "object reference");
    if let Some(ObjectReference {
        id: _,
        scheme_id: _,
    }) = object_reference
    {}

    gate.list(supporting_documents, En, "BG-24", "supporting documents");
    for SupportingDocument {
        id: _,
        description: _,
        uri: _,
        attachment,
    } in supporting_documents
    {
        if let Some(DocumentAttachment {
            content: _,
            mime_code: _,
            filename: _,
        }) = attachment
        {}
    }

    gate.option(project, En, "BT-11", "project reference");
    if let Some(ProjectReference { id: _, name: _ }) = project {}
}

fn restrict_seller(gate: &mut Gate, seller: &mut SellerTradeParty<'_>) {
    let SellerTradeParty {
        id,
        global_id,
        name: _,
        description,
        specified_legal_organization,
        contact,
        postal_trade_address,
        uri_universal_communication,
        specified_tax_registration,
    } = seller;

    gate.list(id, Wl, "BT-29", "seller identifier");
    gate.list(global_id, Wl, "BT-29", "seller global identifier");
    for GlobalID {
        scheme_id: _,
        value: _,
    } in global_id
    {}
    gate.option(description, En, "BT-33", "seller description");
    if let Some(SpecifiedLegalOrganization {
        id: _,
        trading_business_name,
    }) = specified_legal_organization
    {
        gate.option(trading_business_name, Wl, "BT-28", "seller trading name");
    }
    restrict_contact(
        gate,
        contact,
        [
            ("BT-41", "seller contact name"),
            ("BT-41", "seller contact department"),
            ("BT-42", "seller contact telephone"),
            ("BT-43", "seller contact email"),
            ("BG-6", "seller contact"),
        ],
    );
    restrict_address(
        gate,
        postal_trade_address,
        [
            ("BT-38", "postcode"),
            ("BT-35", "address line one"),
            ("BT-36", "address line two"),
            ("BT-162", "address line three"),
            ("BT-37", "city"),
            ("BT-39", "seller region"),
        ],
    );
    gate.option(
        uri_universal_communication,
        Wl,
        "BT-34",
        "seller electronic address",
    );
    if let Some(URIUniversalCommunication {
        uriid: UriId {
            scheme_id: _,
            value: _,
        },
    }) = uri_universal_communication
    {}
    for SpecifiedTaxRegistration { id: _ } in specified_tax_registration {}
}

fn restrict_buyer(gate: &mut Gate, buyer: &mut BuyerTradeParty<'_>) {
    let BuyerTradeParty {
        name: _,
        specified_legal_organization,
        contact,
        postal_trade_address,
        specified_tax_registration,
    } = buyer;

    for SpecifiedTaxRegistration { id: _ } in specified_tax_registration.iter() {}
    gate.list(
        specified_tax_registration,
        Wl,
        "BT-48",
        "buyer VAT identifier",
    );

    if let Some(SpecifiedLegalOrganization {
        id: _,
        trading_business_name,
    }) = specified_legal_organization
    {
        gate.option(trading_business_name, En, "BT-45", "buyer trading name");
    }
    restrict_contact(
        gate,
        contact,
        [
            ("BT-56", "buyer contact name"),
            ("BT-56", "buyer contact department"),
            ("BT-57", "buyer contact telephone"),
            ("BT-58", "buyer contact email"),
            ("BG-9", "buyer contact"),
        ],
    );
    if let Some(address) = postal_trade_address {
        restrict_address(
            gate,
            address,
            [
                ("BT-53", "postcode"),
                ("BT-50", "address line one"),
                ("BT-51", "address line two"),
                ("BT-163", "address line three"),
                ("BT-52", "city"),
                ("BT-54", "buyer region"),
            ],
        );
        // The buyer address as a whole starts with Basic Without Lines.
        let has_country = address.country_id != CountryCode::NotSet;
        gate.reject(has_country, Some(Wl), "BT-55", "buyer country");
        if gate.reject(true, Some(Wl), "BG-8", "buyer address") {
            *postal_trade_address = None;
        }
    }
}

/// `fields`: person, department, telephone, email and the contact itself.
fn restrict_contact(
    gate: &mut Gate,
    contact: &mut Option<TradeContact<'_>>,
    fields: [(&'static str, &'static str); 5],
) {
    let Some(TradeContact {
        person_name,
        department_name,
        telephone,
        email,
    }) = contact
    else {
        return;
    };
    let present = [
        person_name.is_some(),
        department_name.is_some(),
        telephone.is_some(),
        email.is_some(),
    ];
    let before = gate.found.len();
    for (present, (term, name)) in present.into_iter().zip(fields) {
        gate.reject(present, Some(En), term, name);
    }
    // An empty contact is reported as such.
    let (term, name) = fields[4];
    gate.reject(before == gate.found.len(), Some(En), term, name);
    if gate.found.len() > before {
        *contact = None;
    }
}

/// `fields`: postcode, lines one to three, city and region. The country is
/// allowed wherever the address is.
fn restrict_address(
    gate: &mut Gate,
    address: &mut PostalTradeAddress<'_>,
    fields: [(&'static str, &'static str); 6],
) {
    let PostalTradeAddress {
        postcode_code,
        line_one,
        line_two,
        line_three,
        city_name,
        country_id: _,
        region,
    } = address;
    let values = [
        postcode_code,
        line_one,
        line_two,
        line_three,
        city_name,
        region,
    ];
    for (value, (term, name)) in values.into_iter().zip(fields) {
        gate.option(value, Wl, term, name);
    }
}

/// For an address that is gated as a whole by its parent.
fn allowed_with_parent(address: &PostalTradeAddress<'_>) {
    let PostalTradeAddress {
        postcode_code: _,
        line_one: _,
        line_two: _,
        line_three: _,
        city_name: _,
        country_id: _,
        region: _,
    } = address;
}

fn restrict_delivery(gate: &mut Gate, delivery: &mut ApplicableHeaderTradeDelivery<'_>) {
    let ApplicableHeaderTradeDelivery {
        ship_to,
        actual_delivery_supply_chain_event,
        receiving_advice_reference,
    } = delivery;

    gate.option(ship_to, Wl, "BG-15", "ship-to address");
    if let Some(ShipTo { address }) = ship_to {
        allowed_with_parent(address);
    }
    gate.option(
        actual_delivery_supply_chain_event,
        Wl,
        "BT-72",
        "delivery date",
    );
    if let Some(ActualDeliverySupplyChainEvent {
        occurrence_date_time:
            None
            | Some(OccurrenceDateTime {
                actual_delivery_date: _,
            }),
    }) = actual_delivery_supply_chain_event
    {}
    gate.option(
        receiving_advice_reference,
        En,
        "BT-15",
        "receiving advice reference",
    );
}

fn restrict_settlement(gate: &mut Gate, settlement: &mut ApplicableHeaderTradeSettlement<'_>) {
    let ApplicableHeaderTradeSettlement {
        creditor_reference_id,
        tax_currency_code,
        invoice_currency_code: _,
        specified_trade_settlement_payment_means: payment_means,
        applicable_trade_tax: taxes,
        billing_specified_period: invoice_period,
        specified_trade_allowance_charge: charges,
        specified_trade_payment_terms: payment_terms,
        specified_trade_settlement_header_monetary_summation: totals,
        invoice_referenced_document,
    } = settlement;

    if let Some(InvoiceReferencedDocument {
        issuer_assigned_id: _,
        formatted_issue_date_time: _,
    }) = invoice_referenced_document
    {}
    gate.option(
        invoice_referenced_document,
        Wl,
        "BG-3",
        "preceding invoice reference",
    );

    gate.option(
        creditor_reference_id,
        Wl,
        "BT-90",
        "bank assigned creditor identifier",
    );
    gate.option(tax_currency_code, Wl, "BT-6", "VAT accounting currency");

    if let Some(BillingSpecifiedPeriod { start: _, end: _ }) = invoice_period {}
    gate.option(invoice_period, Wl, "BG-14", "invoicing period");

    for means in payment_means.iter_mut() {
        restrict_payment_means(gate, means);
    }
    if gate.level < Wl {
        payment_means.clear();
    }

    for tax in taxes.iter_mut() {
        restrict_vat_breakdown(gate, tax);
    }
    gate.list(taxes, Wl, "BG-23", "VAT breakdown");

    for SpecifiedTradeAllowanceCharge {
        charge_indicator: ChargeIndicator { indicator },
        calculation_percent: _,
        basis_amount: _,
        actual_amount: _,
        reason_code: _,
        reason: _,
        category_trade_tax:
            CategoryTradeTax {
                type_code: _,
                category_code: _,
                rate_applicable_percent: _,
            },
    } in charges.iter()
    {
        if *indicator {
            gate.reject(true, Some(Wl), "BG-21", "document charge");
        } else {
            gate.reject(true, Some(Wl), "BG-20", "document allowance");
        }
    }
    if gate.level < Wl {
        charges.clear();
    }

    if let Some(SpecifiedTradePaymentTerms {
        description,
        due_date_time,
        direct_debit_mandate_id,
    }) = payment_terms
    {
        if let Some(DueDateDateTime {
            payment_due_date: _,
        }) = due_date_time
        {}
        gate.reject(
            due_date_time.is_some(),
            Some(Wl),
            "BT-9",
            "payment due date",
        );
        gate.reject(description.is_some(), Some(Wl), "BT-20", "payment terms");
        gate.reject(
            direct_debit_mandate_id.is_some(),
            Some(Wl),
            "BT-89",
            "direct debit mandate",
        );
        if gate.level < Wl {
            *payment_terms = None;
        }
    }

    restrict_totals(gate, totals);
}

fn restrict_payment_means(gate: &mut Gate, means: &mut SpecifiedTradeSettlementPaymentMeans<'_>) {
    let SpecifiedTradeSettlementPaymentMeans {
        type_code: _,
        information,
        applicable_trade_settlement_financial_card: card,
        payer_financial_account: payer_account,
        payee_party_creditor_financial_account: payee_account,
        payee_financial_institution_bic_id: bic,
    } = means;

    gate.option(information, En, "BT-82", "payment information");
    if let Some(FinancialCard {
        id: _,
        cardholder_name,
    }) = card
    {
        gate.reject(true, Some(En), "BT-87", "payment card number");
        gate.reject(
            cardholder_name.is_some(),
            Some(En),
            "BG-18",
            "cardholder name",
        );
        if gate.level < En {
            *card = None;
        }
    }
    if let Some(PayeeFinancialAccount {
        iban_id: _,
        account_name,
        proprietary_id: _,
    }) = payee_account
    {
        gate.option(account_name, En, "BT-85", "payee account name");
    }
    gate.option(bic, En, "BT-86", "payee BIC");
    if let Some(PayeeFinancialInstitutionBICID { bic_id: _ }) = bic {}
    if let Some(PayerFinancialAccount { iban_id: _ }) = payer_account {}

    // The caller removes the payment means as a whole.
    gate.reject(true, Some(Wl), "BT-81", "payment means");
    gate.reject(
        payer_account.is_some(),
        Some(Wl),
        "BT-91",
        "debited account",
    );
    gate.reject(payee_account.is_some(), Some(Wl), "BT-84", "payee account");
}

fn restrict_vat_breakdown(gate: &mut Gate, tax: &mut ApplicableTradeTax<'_>) {
    let ApplicableTradeTax {
        calculated_amount: _,
        type_code: _,
        exemption_reason,
        basis_amount: _,
        category_code: _,
        exemption_reason_code,
        tax_point,
        rate_applicable_percent: _,
    } = tax;

    match tax_point {
        Some(TaxPoint::Date(_)) => gate.option(tax_point, En, "BT-7", "VAT point date"),
        Some(TaxPoint::DateCode(_)) => gate.option(tax_point, Wl, "BT-8", "VAT point date code"),
        None => {}
    }
    // The caller removes the breakdown as a whole.
    gate.reject(
        exemption_reason.is_some(),
        Some(Wl),
        "BT-120",
        "exemption reason",
    );
    gate.reject(
        exemption_reason_code.is_some(),
        Some(Wl),
        "BT-121",
        "exemption reason code",
    );
}

fn restrict_totals(gate: &mut Gate, totals: &mut SpecifiedTradeSettlementHeaderMonetarySummation) {
    let SpecifiedTradeSettlementHeaderMonetarySummation {
        line_total_amount,
        charge_total_amount,
        allowance_total_amount,
        tax_basis_total_amount: _,
        tax_total_amount,
        accounting_tax_total_amount,
        grand_total_amount: _,
        total_prepaid_amount,
        due_payable_amount: _,
    } = totals;

    if let Some(TaxTotalAmount {
        currency_id: _,
        amount: _,
    }) = tax_total_amount
    {}
    gate.option(line_total_amount, Wl, "BT-106", "line total");
    gate.option(charge_total_amount, Wl, "BT-108", "charge total");
    gate.option(allowance_total_amount, Wl, "BT-107", "allowance total");
    gate.option(
        accounting_tax_total_amount,
        Wl,
        "BT-111",
        "VAT total in accounting currency",
    );
    gate.option(total_prepaid_amount, Wl, "BT-113", "prepaid amount");
}

fn restrict_line(gate: &mut Gate, line: &mut IncludedSupplyChainTradeLineItem<'_>) {
    let IncludedSupplyChainTradeLineItem {
        associated_document_line_document:
            AssociatedDocumentLineDocument {
                line_id: _,
                included_note,
            },
        specified_trade_product: product,
        specified_line_trade_agreement: agreement,
        specified_line_trade_delivery:
            SpecifiedLineTradeDelivery {
                billed_quantity:
                    BilledQuantity {
                        unit_code: _,
                        value: _,
                    },
            },
        specified_line_trade_settlement: settlement,
    } = line;

    gate.option(included_note, Basic, "BT-127", "line note");
    restrict_product(gate, product);

    let SpecifiedLineTradeAgreement {
        buyer_order_line_id,
        gross_price_product_trade_price: gross_price,
        net_price_product_trade_price: NetPriceProductTradePrice { charge_amount: _ },
    } = agreement;
    gate.option(buyer_order_line_id, En, "BT-132", "order line reference");
    gate.option(gross_price, Basic, "BT-148", "gross price");
    if let Some(GrossPriceProductTradePrice { charge_amount: _ }) = gross_price {}

    restrict_line_settlement(gate, settlement);
}

fn restrict_product(gate: &mut Gate, product: &mut SpecifiedTradeProduct<'_>) {
    let SpecifiedTradeProduct {
        global_id,
        seller_assigned_id,
        buyer_assigned_id,
        name: _,
        description,
        characteristics,
        classifications,
        origin_country,
    } = product;

    gate.option(global_id, Basic, "BT-157", "item global identifier");
    if let Some(GlobalID {
        scheme_id: _,
        value: _,
    }) = global_id
    {}
    gate.option(seller_assigned_id, En, "BT-155", "seller item ID");
    gate.option(buyer_assigned_id, En, "BT-156", "buyer item ID");
    gate.option(description, En, "BT-154", "item description");
    gate.list(characteristics, En, "BG-32", "item attributes");
    for ProductCharacteristic { name: _, value: _ } in characteristics {}
    gate.list(classifications, En, "BT-158", "item classification");
    for ProductClassification {
        code: _,
        list_id: _,
        list_version_id: _,
    } in classifications
    {}
    gate.option(origin_country, En, "BT-159", "item origin country");
}

fn restrict_line_settlement(gate: &mut Gate, settlement: &mut SpecifiedLineTradeSettlement<'_>) {
    let SpecifiedLineTradeSettlement {
        applicable_trade_tax:
            ApplicableTradeTax {
                calculated_amount,
                type_code: _,
                exemption_reason,
                basis_amount,
                category_code: _,
                exemption_reason_code,
                tax_point,
                rate_applicable_percent: _,
            },
        billing_period,
        specified_trade_allowance_charge: charges,
        specified_trade_settlement_line_monetary_summation:
            SpecifiedTradeSettlementLineMonetarySummation {
                line_total_amount: _,
            },
        object_reference,
        buyer_accounting_reference,
    } = settlement;

    gate.option(billing_period, Basic, "BG-26", "line period");
    if let Some(BillingSpecifiedPeriod { start: _, end: _ }) = billing_period {}

    for SpecifiedLineTradeAllowanceCharge {
        charge_indicator: ChargeIndicator { indicator },
        calculation_percent: _,
        basis_amount: _,
        actual_amount: _,
        reason_code: _,
        reason: _,
    } in charges.iter()
    {
        if *indicator {
            gate.reject(true, Some(Basic), "BG-28", "line charge");
        } else {
            gate.reject(true, Some(Basic), "BG-27", "line allowance");
        }
    }
    if gate.level < Basic {
        charges.clear();
    }

    gate.option(object_reference, En, "BT-128", "line object reference");
    if let Some(ObjectReference {
        id: _,
        scheme_id: _,
    }) = object_reference
    {}
    gate.option(
        buyer_accounting_reference,
        En,
        "BT-133",
        "line accounting reference",
    );

    gate.never(calculated_amount, "BT-117", "line VAT amount");
    gate.never(basis_amount, "BT-116", "line VAT basis amount");
    gate.never(exemption_reason, "BT-120", "line exemption reason");
    gate.never(
        exemption_reason_code,
        "BT-121",
        "line exemption reason code",
    );
    gate.never(tax_point, "BT-7", "line VAT point date");
}
