use super::agreement::{ObjectReference, PostalTradeAddress};
use super::context_document::Document;
use super::context_document::DocumentContext;
use super::line_item::SupplyChainTradeTransaction;
use super::settlement::{TaxPoint, TradeAllowanceChargeReasonCode};
use super::xml_cleanup::remove_empty_elements;
use crate::components::enums::country_code::CountryCode;
use crate::components::enums::specification_level::SpecificationLevel;
use serde::{Serialize, Serializer};

//Specifications
#[derive(Debug)]
pub struct Invoice<'invoice> {
    //Namespaces
    xmlns_xsi: &'static str,
    xmlns_qdt: &'static str,
    xmlns_udt: &'static str,
    xmlns_rsm: &'static str,
    xmlns_ram: &'static str,

    //Document
    pub context: DocumentContext<'invoice>,
    pub document: Document<'invoice>,

    //Supply chain trade transaction
    pub supply_chain_trade_transaction: SupplyChainTradeTransaction<'invoice>,
}

impl<'invoice> Invoice<'invoice> {
    pub fn new(
        context: DocumentContext<'invoice>,
        document: Document<'invoice>,
        supply_chain_trade_transaction: SupplyChainTradeTransaction<'invoice>,
    ) -> Self {
        Self {
            xmlns_xsi: "http://www.w3.org/2001/XMLSchema-instance",
            xmlns_qdt: "urn:un:unece:uncefact:data:standard:QualifiedDataType:100",
            xmlns_udt: "urn:un:unece:uncefact:data:standard:UnqualifiedDataType:100",
            xmlns_rsm: "urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100",
            xmlns_ram:
                "urn:un:unece:uncefact:data:standard:ReusableAggregateBusinessInformationEntity:100",
            context,
            document,
            supply_chain_trade_transaction,
        }
    }

    pub fn to_xml_string(&self) -> Result<String, String> {
        match quick_xml::se::to_string(&self) {
            Ok(xml_string) => Ok(format!(
                "<?xml version='1.0' encoding='UTF-8'?>{}",
                remove_empty_elements(xml_string)
            )),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Checks that can only be made on the finished invoice. The fields are
    /// public, so this also runs on serialization.
    pub(crate) fn validate(&self) -> Result<(), String> {
        let level = self.context.guideline.id;
        // Replaced by field-by-field profile rules in step 5 of `rework.md`.
        if !matches!(
            level,
            SpecificationLevel::En16931 | SpecificationLevel::XRechnung
        ) && self.uses_en16931_fields()
        {
            return Err("EN 16931 fields require the EN 16931 or XRechnung profile".into());
        }

        let transaction = &self.supply_chain_trade_transaction;
        let agreement = &transaction.applicable_header_trade_agreement;
        let delivery = &transaction.applicable_header_trade_delivery;
        let settlement = &transaction.applicable_header_trade_settlement;
        let seller = &agreement.seller_trade_party;
        let buyer = &agreement.buyer_trade_party;

        match (
            &settlement.tax_currency_code,
            &settlement
                .specified_trade_settlement_header_monetary_summation
                .accounting_tax_total_amount,
        ) {
            (None, None) => {}
            (Some(code), Some(tax)) if code.as_str() == tax.currency_id.as_str() => {
                if code.as_str() == settlement.invoice_currency_code.as_str() {
                    return Err("VAT accounting currency must differ from invoice currency".into());
                }
                if !tax.amount.is_finite() {
                    return Err("VAT accounting currency amount must be finite".into());
                }
            }
            _ => {
                return Err("VAT accounting currency code and amount must be given together".into())
            }
        }

        for (name, value) in [
            ("seller description", seller.description),
            ("seller region", seller.postal_trade_address.region),
            ("buyer region", buyer.postal_trade_address.region),
            ("seller order reference", agreement.seller_order_reference),
            ("tender reference", agreement.tender_reference),
            (
                "receiving advice reference",
                delivery.receiving_advice_reference,
            ),
        ] {
            validate_optional_text(name, value)?;
        }
        if let Some(project) = &agreement.project {
            require_text("project ID", project.id)?;
            require_text("project name", project.name)?;
        }
        if let Some(reference) = &agreement.object_reference {
            validate_object_reference(reference)?;
        }
        for document in &agreement.supporting_documents {
            require_text("supporting document ID", document.id)?;
            validate_optional_text("supporting document description", document.description)?;
            validate_optional_text("supporting document URI", document.uri)?;
            if let Some(attachment) = &document.attachment {
                if !matches!(
                    attachment.mime_code,
                    "application/pdf"
                        | "application/vnd.oasis.opendocument.spreadsheet"
                        | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                        | "image/jpeg"
                        | "image/png"
                        | "text/csv"
                ) {
                    return Err("Attachment MIME code is not permitted by EN 16931".into());
                }
                require_text("attachment filename", attachment.filename)?;
                if attachment.content.is_empty() {
                    return Err("Attachment content must not be empty".into());
                }
            }
        }
        if let Some(representative) = &agreement.tax_representative {
            require_text("tax representative name", representative.name)?;
            require_text("tax representative VAT ID", representative.vat_id)?;
            validate_address(&representative.address)?;
        }
        if let Some(ship) = &delivery.ship_to {
            validate_address(&ship.address)?;
        }
        for contact in [&seller.contact, &buyer.contact].into_iter().flatten() {
            if contact.person_name.is_some() && contact.department_name.is_some() {
                return Err("A contact cannot have both a person and department name".into());
            }
            if contact.person_name.is_none()
                && contact.department_name.is_none()
                && contact.telephone.is_none()
                && contact.email.is_none()
            {
                return Err("Contact must contain at least one field".into());
            }
            for (name, value) in [
                ("contact person", contact.person_name),
                ("contact department", contact.department_name),
                ("contact telephone", contact.telephone),
                ("contact email", contact.email),
            ] {
                validate_optional_text(name, value)?;
            }
        }

        for tax in &settlement.applicable_trade_tax {
            if let Some(TaxPoint::DateCode(code)) = tax.tax_point {
                if !matches!(code, "5" | "29" | "72") {
                    return Err("VAT point date code must be 5, 29, or 72".into());
                }
            }
        }
        for charge in &settlement.specified_trade_allowance_charge {
            let tax = &charge.category_trade_tax;
            if tax.type_code != "VAT" {
                return Err("Document allowance or charge tax type must be VAT".into());
            }
            if tax.rate_applicable_percent.is_some_and(|r| !r.is_finite()) {
                return Err("Document allowance or charge VAT rate must be finite".into());
            }
            validate_charge(
                charge.charge_indicator.indicator,
                charge.reason_code,
                charge.reason,
                [
                    Some(charge.actual_amount),
                    charge.calculation_percent,
                    charge.basis_amount,
                ],
            )?;
        }

        for line in &transaction.included_supply_chain_trade_line_items {
            let product = &line.specified_trade_product;
            let line_settlement = &line.specified_line_trade_settlement;
            for (name, value) in [
                ("seller item ID", product.seller_assigned_id),
                ("buyer item ID", product.buyer_assigned_id),
                (
                    "buyer order line ID",
                    line.specified_line_trade_agreement.buyer_order_line_id,
                ),
                (
                    "buyer accounting reference",
                    line_settlement.buyer_accounting_reference,
                ),
            ] {
                validate_optional_text(name, value)?;
            }
            if let Some(reference) = &line_settlement.object_reference {
                validate_object_reference(reference)?;
            }
            if product.origin_country == Some(CountryCode::NotSet) {
                return Err("Item origin country must be set".into());
            }
            for characteristic in &product.characteristics {
                require_text("item characteristic name", characteristic.name)?;
                require_text("item characteristic value", characteristic.value)?;
            }
            for classification in &product.classifications {
                require_text("item classification code", classification.code)?;
                require_text("item classification list ID", classification.list_id)?;
                validate_optional_text(
                    "item classification list version",
                    classification.list_version_id,
                )?;
            }
            if line_settlement.applicable_trade_tax.tax_point.is_some() {
                return Err("The VAT point date belongs in the VAT breakdown".into());
            }
            if let Some(period) = line_settlement.billing_period {
                if matches!((period.start, period.end), (Some(start), Some(end)) if start > end) {
                    return Err("Invoice line period start must not be after its end".into());
                }
            }
            for charge in &line_settlement.specified_trade_allowance_charge {
                validate_charge(
                    charge.charge_indicator.indicator,
                    charge.reason_code,
                    charge.reason,
                    [
                        Some(charge.actual_amount),
                        charge.calculation_percent,
                        charge.basis_amount,
                    ],
                )?;
            }
        }
        Ok(())
    }

    fn uses_en16931_fields(&self) -> bool {
        let transaction = &self.supply_chain_trade_transaction;
        let agreement = &transaction.applicable_header_trade_agreement;
        let delivery = &transaction.applicable_header_trade_delivery;
        let settlement = &transaction.applicable_header_trade_settlement;
        let seller = &agreement.seller_trade_party;
        let buyer = &agreement.buyer_trade_party;
        seller.description.is_some()
            || seller.contact.is_some()
            || buyer.contact.is_some()
            || seller.postal_trade_address.region.is_some()
            || buyer.postal_trade_address.region.is_some()
            || agreement.tax_representative.is_some()
            || agreement.seller_order_reference.is_some()
            || agreement.tender_reference.is_some()
            || agreement.object_reference.is_some()
            || !agreement.supporting_documents.is_empty()
            || agreement.project.is_some()
            || delivery.ship_to.is_some()
            || delivery.receiving_advice_reference.is_some()
            || settlement.tax_currency_code.is_some()
            || settlement
                .applicable_trade_tax
                .iter()
                .any(|tax| tax.tax_point.is_some())
            || transaction
                .included_supply_chain_trade_line_items
                .iter()
                .any(|line| {
                    let product = &line.specified_trade_product;
                    let settlement = &line.specified_line_trade_settlement;
                    product.seller_assigned_id.is_some()
                        || product.buyer_assigned_id.is_some()
                        || product.origin_country.is_some()
                        || !product.classifications.is_empty()
                        || !product.characteristics.is_empty()
                        || line
                            .specified_line_trade_agreement
                            .buyer_order_line_id
                            .is_some()
                        || settlement.billing_period.is_some()
                        || settlement.object_reference.is_some()
                        || settlement.buyer_accounting_reference.is_some()
                })
    }
}

#[derive(Serialize)]
#[serde(rename = "rsm:CrossIndustryInvoice")]
struct RootElement<'s, 'a> {
    #[serde(rename = "@xmlns:xsi")]
    xsi: &'static str,
    #[serde(rename = "@xmlns:qdt")]
    qdt: &'static str,
    #[serde(rename = "@xmlns:udt")]
    udt: &'static str,
    #[serde(rename = "@xmlns:rsm")]
    rsm: &'static str,
    #[serde(rename = "@xmlns:ram")]
    ram: &'static str,
    #[serde(rename = "rsm:ExchangedDocumentContext")]
    context: &'s DocumentContext<'a>,
    #[serde(rename = "rsm:ExchangedDocument")]
    document: &'s Document<'a>,
    #[serde(rename = "rsm:SupplyChainTradeTransaction")]
    transaction: &'s SupplyChainTradeTransaction<'a>,
}

impl Serialize for Invoice<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.validate().map_err(serde::ser::Error::custom)?;
        RootElement {
            xsi: self.xmlns_xsi,
            qdt: self.xmlns_qdt,
            udt: self.xmlns_udt,
            rsm: self.xmlns_rsm,
            ram: self.xmlns_ram,
            context: &self.context,
            document: &self.document,
            transaction: &self.supply_chain_trade_transaction,
        }
        .serialize(serializer)
    }
}

fn require_text(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err(format!("{name} must not be empty"));
    }
    Ok(())
}

fn validate_optional_text(name: &str, value: Option<&str>) -> Result<(), String> {
    if let Some(value) = value {
        require_text(name, value)?;
    }
    Ok(())
}

fn validate_object_reference(reference: &ObjectReference<'_>) -> Result<(), String> {
    require_text("object reference ID", reference.id)?;
    validate_optional_text("object reference scheme", reference.scheme_id)
}

fn validate_address(address: &PostalTradeAddress<'_>) -> Result<(), String> {
    if address.country_id == CountryCode::NotSet {
        return Err("Address country must be set".into());
    }
    for (name, value) in [
        ("address postcode", address.postcode_code),
        ("address line one", address.line_one),
        ("address line two", address.line_two),
        ("address line three", address.line_three),
        ("address city", address.city_name),
        ("address region", address.region),
    ] {
        validate_optional_text(name, value)?;
    }
    Ok(())
}

/// `amounts` holds the actual amount, the percentage and the basis amount.
fn validate_charge(
    is_charge: bool,
    reason_code: Option<TradeAllowanceChargeReasonCode>,
    reason: Option<&str>,
    amounts: [Option<f64>; 3],
) -> Result<(), String> {
    if matches!(
        (reason_code, is_charge),
        (Some(TradeAllowanceChargeReasonCode::Allowance(_)), true)
            | (Some(TradeAllowanceChargeReasonCode::Charge(_)), false)
    ) {
        return Err("Allowance or charge reason code does not match the charge indicator".into());
    }
    if reason_code.is_none() && reason.is_none() {
        return Err("An allowance or charge requires a reason or reason code".into());
    }
    validate_optional_text("allowance or charge reason", reason)?;
    if amounts
        .into_iter()
        .flatten()
        .any(|value| !value.is_finite())
    {
        return Err("Allowance or charge amounts and percentages must be finite".into());
    }
    Ok(())
}
