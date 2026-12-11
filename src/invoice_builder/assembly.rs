use super::{InvoiceBuilder, InvoiceBuilderError};
use crate::components::enums::payment_means_code::PaymentMeansCode;
use crate::components::enums::specification_level::SpecificationLevel;
use crate::components::structs::*;

/// Treats empty or whitespace-only strings as absent so they are omitted from the XML.
fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|v| !v.trim().is_empty())
}

impl<'invoice_builder> InvoiceBuilder<'invoice_builder> {
    fn has_additional_fields(&self) -> bool {
        self.sellers_defined_trade_contact
            .as_ref()
            .and_then(|contact| contact.email)
            .is_some()
            || self
                .buyers_defined_trade_contact
                .as_ref()
                .and_then(|contact| contact.email)
                .is_some()
            || self.seller_region.is_some()
            || self.buyer_region.is_some()
            || self.tax_representative.is_some()
            || self.ship_to.is_some()
            || self.seller_order_reference.is_some()
            || self.tender_reference.is_some()
            || self.object_reference.is_some()
            || !self.supporting_documents.is_empty()
            || self.project.is_some()
            || self.receiving_advice_reference.is_some()
            || self.accounting_currency_tax.is_some()
            || self.tax_point.is_some()
    }

    // What the whole crate is actually about
    pub fn to_xml_string(
        mut self,
        specification_level: SpecificationLevel,
    ) -> Result<String, String> {
        let built_invoice = self.build(specification_level).map_err(|e| e.to_string())?;

        built_invoice.to_xml_string()
    }

    //Build itself
    pub fn build(
        &mut self,
        specification_level: SpecificationLevel,
    ) -> Result<Invoice<'invoice_builder>, String> {
        let supported = matches!(
            specification_level,
            SpecificationLevel::En16931 | SpecificationLevel::XRechnung
        );
        if self.has_additional_fields() && !supported {
            return Err("EN 16931 fields require the EN 16931 or XRechnung profile".into());
        }
        let invoice = self.build_base(specification_level)?;
        invoice.validate()?;
        Ok(invoice)
    }

    fn build_base(
        &mut self,
        specification_level: SpecificationLevel,
    ) -> Result<Invoice<'invoice_builder>, String> {
        //Check if none of the fields is empty
        self.all_fields_are_set(specification_level)?;

        if non_empty(self.payer_financial_account_ibanid).is_some()
            || self
                .payee_financial_account_proprietary_id
                .is_some()
            || self
                .payee_financial_account_info
                .is_some()
            || self
                .specified_trade_settlement_payment_means_type_code
                .is_some()
            || self
                .specified_trade_settlement_payment_means_information
                .is_some()
            || self.applicable_settlement_financial_card.is_some()
        {
            if self.specified_trade_settlement_payment_means.is_empty() {
                self.specified_trade_settlement_payment_means
                    .push(SpecifiedTradeSettlementPaymentMeans {
                        type_code: self
                            .specified_trade_settlement_payment_means_type_code
                            .map(PaymentMeansCode::MutuallyDefined)
                            .unwrap_or(PaymentMeansCode::CreditTransfer),
                        information: non_empty(
                            self.specified_trade_settlement_payment_means_information,
                        ),
                        applicable_trade_settlement_financial_card: None,
                        payer_financial_account: None,
                        payee_party_creditor_financial_account: None,
                        payee_financial_institution_bic_id: None,
                    });
            }
            let payment_means = &mut self.specified_trade_settlement_payment_means[0];
            payment_means.type_code = self
                .specified_trade_settlement_payment_means_type_code
                .map(PaymentMeansCode::MutuallyDefined)
                .unwrap_or(PaymentMeansCode::CreditTransfer);
            payment_means.information =
                non_empty(self.specified_trade_settlement_payment_means_information);
            if let Some(card) = self.applicable_settlement_financial_card {
                payment_means.applicable_trade_settlement_financial_card = Some(card);
            }
            if let Some(ibanid) =
                non_empty(self.payer_financial_account_ibanid)
            {
                payment_means.payer_financial_account =
                    Some(PayerFinancialAccount {
                        iban_id: ibanid,
                    });
            }
            if let Some(info) = self.payee_financial_account_info {
                payment_means.payee_party_creditor_financial_account = Some(info.account);
                payment_means.payee_financial_institution_bic_id =
                    info.payee_financial_institution_bic_id;
            }
        }

        let invoice_currency_code = self
            .invoice_currency_code
            .ok_or_else(|| InvoiceBuilderError::MissingField("invoice_currency_code".to_string()))
            .map_err(|error| error.to_string())?;
        let tax_total_amount = self
            .tax_total_amount
            .ok_or_else(|| InvoiceBuilderError::MissingField("tax_total_amount".to_string()))
            .map_err(|error| error.to_string())?;
        let mut monetary_summation = self.monetary_summation.clone();
        monetary_summation.tax_total_amount =
            Some(TaxTotalAmount::new(invoice_currency_code, tax_total_amount));

        // Below EN 16931 the contacts and the seller description are left out.
        let en16931 = matches!(
            specification_level,
            SpecificationLevel::En16931 | SpecificationLevel::XRechnung
        );
        monetary_summation.accounting_tax_total_amount = self.accounting_currency_tax.clone();
        let mut applicable_trade_tax = self.applicable_trade_tax.clone();
        if let Some(tax_point) = self.tax_point {
            for tax in &mut applicable_trade_tax {
                tax.tax_point = Some(tax_point);
            }
        }
        let mut delivery =
            ApplicableHeaderTradeDelivery::new_with_event(self.occurrence_date.clone());
        delivery.ship_to = self.ship_to.clone();
        delivery.receiving_advice_reference = self.receiving_advice_reference;

        // Build the invoice structure
        Ok(Invoice::new(
            DocumentContext {
                business_process: self.business_process.map(|id| BusinessProcess { id }),
                guideline: Guideline {
                    id: specification_level,
                },
            },
            Document {
                id: self
                    .invoice_nr
                    .ok_or_else(|| InvoiceBuilderError::MissingField("invoice_nr".to_string()))
                    .map_err(|error| error.to_string())?,
                type_code: self
                    .invoice_type_code
                    .ok_or_else(|| {
                        InvoiceBuilderError::MissingField("invoice_type_code".to_string())
                    })
                    .map_err(|error| error.to_string())?,
                issue_date_time: IssueDateTime {
                    date_time_string: self
                        .date_of_issue
                        .clone()
                        .ok_or_else(|| {
                            InvoiceBuilderError::MissingField("date_of_issue".to_string())
                        })
                        .map_err(|error| error.to_string())?,
                },
                included_note: self.document_notes.clone().filter(|notes| !notes.is_empty()),
            },
            SupplyChainTradeTransaction {
                included_supply_chain_trade_line_items: self
                    .included_supply_chain_trade_line_items
                    .clone(),
                applicable_header_trade_agreement: ApplicableHeaderTradeAgreement {
                    buyer_reference: non_empty(self.buyer_reference),
                    seller_trade_party: SellerTradeParty {
                        id: Vec::new(),
                        global_id: Vec::new(),
                        name: self
                            .sellers_name
                            .ok_or_else(|| {
                                InvoiceBuilderError::MissingField("sellers_name".to_string())
                            })
                            .map_err(|error| error.to_string())?,
                        description: self.sellers_description.filter(|_| en16931),
                        contact: self.sellers_defined_trade_contact.clone().filter(|_| en16931),
                        specified_legal_organization: non_empty(self.sellers_specified_legal_organization)
                            .map(|v| SpecifiedLegalOrganization {
                                id: LegalOrganizationID::new(v),
                            }),
                        postal_trade_address: PostalTradeAddress {
                            country_id: self.sellers_postal_trade_address.country_id,
                            postcode_code: non_empty(self.sellers_postal_trade_address.postcode_code),
                            line_one: non_empty(self.sellers_postal_trade_address.line_one),
                            line_two: non_empty(self.sellers_postal_trade_address.line_two),
                            line_three: non_empty(self.sellers_postal_trade_address.line_three),
                            city_name: non_empty(self.sellers_postal_trade_address.city_name),
                            region: self.seller_region,
                        },
                        uri_universal_communication: None,
                        specified_tax_registration: vec![SpecifiedTaxRegistration {
                            id: SpecifiedTaxRegistrationID::new(
                                self.sellers_specified_tax_registration
                                    .ok_or_else(|| {
                                        InvoiceBuilderError::MissingField(
                                            "sellers_specified_tax_registration".to_string(),
                                        )
                                    })
                                    .map_err(|error| error.to_string())?,
                            ),
                        }],
                    },
                    buyer_trade_party: BuyerTradeParty {
                        name: self
                            .buyers_name
                            .ok_or_else(|| {
                                InvoiceBuilderError::MissingField("buyers_name".to_string())
                            })
                            .map_err(|error| error.to_string())?,
                        contact: self.buyers_defined_trade_contact.clone().filter(|_| en16931),
                        specified_legal_organization: non_empty(self.buyers_specified_legal_organization).map(
                            |v| SpecifiedLegalOrganization {
                                id: LegalOrganizationID::new(v),
                            },
                        ),
                        postal_trade_address: PostalTradeAddress {
                            country_id: self.buyers_postal_trade_address.country_id,
                            postcode_code: non_empty(self.buyers_postal_trade_address.postcode_code),
                            line_one: non_empty(self.buyers_postal_trade_address.line_one),
                            line_two: non_empty(self.buyers_postal_trade_address.line_two),
                            line_three: non_empty(self.buyers_postal_trade_address.line_three),
                            city_name: non_empty(self.buyers_postal_trade_address.city_name),
                            region: self.buyer_region,
                        },
                    },
                    tax_representative: self.tax_representative.clone(),
                    seller_order_reference: self.seller_order_reference,
                    tender_reference: self.tender_reference,
                    object_reference: self.object_reference.clone(),
                    supporting_documents: self.supporting_documents.clone(),
                    project: self.project.clone(),
                    buyer_order_referenced_document: non_empty(self.buyers_order_specified_document).map(
                        |v| BuyerOrderReferencedDocument {
                            issuer_assigned_id: v,
                        },
                    ),
                },
                applicable_header_trade_delivery: delivery,
                applicable_header_trade_settlement: ApplicableHeaderTradeSettlement {
                    tax_currency_code: self
                        .accounting_currency_tax
                        .as_ref()
                        .map(|tax| tax.currency_id),
                    invoice_currency_code,
                    specified_trade_settlement_payment_means: self
                        .specified_trade_settlement_payment_means
                        .clone(),
                    applicable_trade_tax,
                    specified_trade_allowance_charge: self.specified_trade_allowance_charge.clone(),
                    specified_trade_payment_terms: self.specified_trade_payment_terms.clone(),
                    specified_trade_settlement_header_monetary_summation: monetary_summation,
                },
            },
        ))
    }
}
