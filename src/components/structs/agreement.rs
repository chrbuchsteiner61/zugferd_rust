use super::line_item::GlobalID;
use crate::components::enums::country_code::CountryCode;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Serialize, Serializer};

#[derive(Serialize, Clone, Debug)]
pub struct ApplicableHeaderTradeAgreement<'invoice> {
    #[serde(rename = "ram:BuyerReference", skip_serializing_if = "Option::is_none")]
    pub buyer_reference: Option<&'invoice str>,
    #[serde(rename = "ram:SellerTradeParty")]
    pub seller_trade_party: SellerTradeParty<'invoice>,
    #[serde(rename = "ram:BuyerTradeParty")]
    pub buyer_trade_party: BuyerTradeParty<'invoice>,
    /// BG-11
    #[serde(
        rename = "ram:SellerTaxRepresentativeTradeParty",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_representative: Option<TaxRepresentative<'invoice>>,
    /// BT-14
    #[serde(
        rename = "ram:SellerOrderReferencedDocument",
        skip_serializing_if = "Option::is_none",
        serialize_with = "seller_order"
    )]
    pub seller_order_reference: Option<&'invoice str>,
    #[serde(
        rename = "ram:BuyerOrderReferencedDocument",
        skip_serializing_if = "Option::is_none"
    )]
    pub buyer_order_referenced_document: Option<BuyerOrderReferencedDocument<'invoice>>,
    /// BT-17
    #[serde(
        rename = "ram:AdditionalReferencedDocument",
        skip_serializing_if = "Option::is_none",
        serialize_with = "tender"
    )]
    pub tender_reference: Option<&'invoice str>,
    /// BT-18
    #[serde(
        rename = "ram:AdditionalReferencedDocument",
        skip_serializing_if = "Option::is_none",
        serialize_with = "object_reference"
    )]
    pub object_reference: Option<ObjectReference<'invoice>>,
    /// BG-24
    #[serde(rename = "ram:AdditionalReferencedDocument")]
    pub supporting_documents: Vec<SupportingDocument<'invoice>>,
    /// BT-11
    #[serde(
        rename = "ram:SpecifiedProcuringProject",
        skip_serializing_if = "Option::is_none"
    )]
    pub project: Option<ProjectReference<'invoice>>,
}

#[derive(Serialize, Clone, Debug)]
pub struct SellerTradeParty<'invoice> {
    #[serde(rename = "ram:ID")]
    pub id: Vec<&'invoice str>,
    #[serde(rename = "ram:GlobalID")]
    pub global_id: Vec<GlobalID<'invoice>>,
    #[serde(rename = "ram:Name")]
    pub name: &'invoice str,
    /// BT-33
    #[serde(rename = "ram:Description", skip_serializing_if = "Option::is_none")]
    pub description: Option<&'invoice str>,
    #[serde(
        rename = "ram:SpecifiedLegalOrganization",
        skip_serializing_if = "Option::is_none"
    )]
    pub specified_legal_organization: Option<SpecifiedLegalOrganization<'invoice>>,
    /// BG-6
    #[serde(
        rename = "ram:DefinedTradeContact",
        skip_serializing_if = "Option::is_none"
    )]
    pub contact: Option<TradeContact<'invoice>>,
    #[serde(rename = "ram:PostalTradeAddress")]
    pub postal_trade_address: PostalTradeAddress<'invoice>,
    #[serde(
        rename = "ram:URIUniversalCommunication",
        skip_serializing_if = "Option::is_none"
    )]
    /// BT-34-00
    pub uri_universal_communication: Option<URIUniversalCommunication<'invoice>>,
    #[serde(rename = "ram:SpecifiedTaxRegistration")]
    pub specified_tax_registration: Vec<SpecifiedTaxRegistration<'invoice>>,
}

#[derive(Serialize, Clone, Debug)]
pub struct LegalOrganizationID<'invoice> {
    #[serde(rename = "@schemeID")]
    scheme_id: &'static str,
    #[serde(rename = "$value")]
    value: &'invoice str,
}

impl<'invoice> LegalOrganizationID<'invoice> {
    pub fn new(value: &'invoice str) -> Self {
        Self {
            scheme_id: "0002",
            value,
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedLegalOrganization<'invoice> {
    #[serde(rename = "ram:ID", skip_serializing_if = "Option::is_none")]
    pub id: Option<LegalOrganizationID<'invoice>>,
    /// BT-28 for the seller, BT-45 for the buyer.
    #[serde(
        rename = "ram:TradingBusinessName",
        skip_serializing_if = "Option::is_none"
    )]
    pub trading_business_name: Option<&'invoice str>,
}

#[derive(Serialize, Clone, Debug)]
pub struct PostalTradeAddress<'invoice> {
    #[serde(rename = "ram:PostcodeCode", skip_serializing_if = "Option::is_none")]
    pub postcode_code: Option<&'invoice str>,
    #[serde(rename = "ram:LineOne", skip_serializing_if = "Option::is_none")]
    pub line_one: Option<&'invoice str>,
    #[serde(rename = "ram:LineTwo", skip_serializing_if = "Option::is_none")]
    pub line_two: Option<&'invoice str>,
    #[serde(rename = "ram:LineThree", skip_serializing_if = "Option::is_none")]
    pub line_three: Option<&'invoice str>,
    #[serde(rename = "ram:CityName", skip_serializing_if = "Option::is_none")]
    pub city_name: Option<&'invoice str>,

    #[serde(rename = "ram:CountryID")]
    pub country_id: CountryCode,
    /// BT-39 and its counterparts for the other parties.
    #[serde(
        rename = "ram:CountrySubDivisionName",
        skip_serializing_if = "Option::is_none"
    )]
    pub region: Option<&'invoice str>,
}

impl<'invoice> Default for PostalTradeAddress<'invoice> {
    fn default() -> Self {
        Self {
            postcode_code: None,
            line_one: None,
            line_two: None,
            line_three: None,
            city_name: None,
            country_id: CountryCode::NotSet,
            region: None,
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedTaxRegistrationID<'invoice> {
    #[serde(rename = "@schemeID")]
    scheme_id: &'static str,
    #[serde(rename = "$value")]
    value: &'invoice str,
}

impl<'invoice> SpecifiedTaxRegistrationID<'invoice> {
    pub fn new(value: &'invoice str) -> Self {
        Self {
            scheme_id: "VA",
            value,
        }
    }
    pub(super) fn is_vat_id(&self) -> bool {
        self.scheme_id == "VA"
    }

    pub fn new_fc(value: &'invoice str) -> Self {
        Self {
            scheme_id: "FC",
            value,
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct SpecifiedTaxRegistration<'invoice> {
    #[serde(rename = "ram:ID")]
    pub id: SpecifiedTaxRegistrationID<'invoice>,
}

#[derive(Serialize, Clone, Debug)]
pub struct URIUniversalCommunication<'invoice> {
    #[serde(rename = "ram:URIID")]
    pub uriid: UriId<'invoice>,
}

#[derive(Serialize, Clone, Debug)]
pub struct UriId<'invoice> {
    #[serde(rename = "@schemeID")]
    pub scheme_id: &'invoice str,
    #[serde(rename = "$value")]
    pub value: &'invoice str,
}

#[derive(Serialize, Clone, Debug)]
pub struct BuyerTradeParty<'invoice> {
    #[serde(rename = "ram:Name")]
    pub name: &'invoice str,
    #[serde(
        rename = "ram:SpecifiedLegalOrganization",
        skip_serializing_if = "Option::is_none"
    )]
    pub specified_legal_organization: Option<SpecifiedLegalOrganization<'invoice>>,
    /// BG-9
    #[serde(
        rename = "ram:DefinedTradeContact",
        skip_serializing_if = "Option::is_none"
    )]
    pub contact: Option<TradeContact<'invoice>>,
    /// BG-8
    #[serde(
        rename = "ram:PostalTradeAddress",
        skip_serializing_if = "Option::is_none"
    )]
    pub postal_trade_address: Option<PostalTradeAddress<'invoice>>,
    /// BT-48: buyer VAT identifier.
    #[serde(
        rename = "ram:SpecifiedTaxRegistration",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub specified_tax_registration: Vec<SpecifiedTaxRegistration<'invoice>>,
}

/// Composite struct for trade contact information (person, department, phone)
#[derive(Serialize, Clone, Copy, Debug)]
pub struct DefinedTradeContact<'invoice> {
    #[serde(rename = "ram:PersonName", skip_serializing_if = "Option::is_none")]
    pub person_name: Option<&'invoice str>,
    #[serde(rename = "ram:DepartmentName", skip_serializing_if = "Option::is_none")]
    pub department_name: Option<&'invoice str>,
    #[serde(rename = "ram:CompleteNumber", skip_serializing_if = "Option::is_none")]
    pub complete_number: Option<&'invoice str>,
}

#[derive(Serialize, Clone, Debug)]
pub struct BuyerOrderReferencedDocument<'invoice> {
    #[serde(rename = "ram:IssuerAssignedID")]
    pub issuer_assigned_id: &'invoice str,
}

#[derive(Clone, Debug, Default)]
pub struct TradeContact<'a> {
    pub person_name: Option<&'a str>,
    pub department_name: Option<&'a str>,
    pub telephone: Option<&'a str>,
    pub email: Option<&'a str>,
}

impl Serialize for TradeContact<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Telephone<'a> {
            #[serde(rename = "ram:CompleteNumber")]
            number: &'a str,
        }
        #[derive(Serialize)]
        struct Email<'a> {
            #[serde(rename = "ram:URIID")]
            uri: &'a str,
        }
        #[derive(Serialize)]
        struct Contact<'a> {
            #[serde(rename = "ram:PersonName", skip_serializing_if = "Option::is_none")]
            person_name: Option<&'a str>,
            #[serde(rename = "ram:DepartmentName", skip_serializing_if = "Option::is_none")]
            department_name: Option<&'a str>,
            #[serde(
                rename = "ram:TelephoneUniversalCommunication",
                skip_serializing_if = "Option::is_none"
            )]
            telephone: Option<Telephone<'a>>,
            #[serde(
                rename = "ram:EmailURIUniversalCommunication",
                skip_serializing_if = "Option::is_none"
            )]
            email: Option<Email<'a>>,
        }
        Contact {
            person_name: self.person_name,
            department_name: self.department_name,
            telephone: self.telephone.map(|number| Telephone { number }),
            email: self.email.map(|uri| Email { uri }),
        }
        .serialize(serializer)
    }
}

/// BG-11
#[derive(Clone, Debug)]
pub struct TaxRepresentative<'a> {
    pub name: &'a str,
    pub vat_id: &'a str,
    pub address: PostalTradeAddress<'a>,
}

impl Serialize for TaxRepresentative<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Representative<'s, 'a> {
            #[serde(rename = "ram:Name")]
            name: &'a str,
            #[serde(rename = "ram:PostalTradeAddress")]
            address: &'s PostalTradeAddress<'a>,
            #[serde(rename = "ram:SpecifiedTaxRegistration")]
            tax_registration: SpecifiedTaxRegistration<'a>,
        }
        Representative {
            name: self.name,
            address: &self.address,
            tax_registration: SpecifiedTaxRegistration {
                id: SpecifiedTaxRegistrationID::new(self.vat_id),
            },
        }
        .serialize(serializer)
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct ProjectReference<'a> {
    #[serde(rename = "ram:ID")]
    pub id: &'a str,
    #[serde(rename = "ram:Name")]
    pub name: &'a str,
}

#[derive(Serialize, Clone, Debug)]
pub struct ObjectReference<'a> {
    pub id: &'a str,
    /// UNTDID 1153 reference type, serialized as `ram:ReferenceTypeCode`.
    pub scheme_id: Option<&'a str>,
}

#[derive(Serialize, Clone, Debug)]
pub struct DocumentAttachment<'a> {
    pub content: &'a [u8],
    /// One of the MIME types permitted by the EN 16931 profile.
    pub mime_code: &'a str,
    pub filename: &'a str,
}

#[derive(Clone, Debug)]
pub struct SupportingDocument<'a> {
    pub id: &'a str,
    pub description: Option<&'a str>,
    pub uri: Option<&'a str>,
    pub attachment: Option<DocumentAttachment<'a>>,
}

impl Serialize for SupportingDocument<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        ReferenceView::supporting(self).serialize(serializer)
    }
}

fn seller_order<S: Serializer>(id: &Option<&str>, serializer: S) -> Result<S::Ok, S::Error> {
    id.map(|id| ReferenceView::id(id, None, None))
        .serialize(serializer)
}

fn tender<S: Serializer>(id: &Option<&str>, serializer: S) -> Result<S::Ok, S::Error> {
    id.map(|id| ReferenceView::id(id, Some("50"), None))
        .serialize(serializer)
}

pub(super) fn object_reference<S: Serializer>(
    reference: &Option<ObjectReference<'_>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    reference
        .as_ref()
        .map(|r| ReferenceView::id(r.id, Some("130"), r.scheme_id))
        .serialize(serializer)
}

#[derive(Serialize)]
struct Attachment<'a> {
    #[serde(rename = "@mimeCode")]
    mime: &'a str,
    #[serde(rename = "@filename")]
    filename: &'a str,
    #[serde(rename = "$value")]
    data: String,
}

#[derive(Serialize)]
pub(super) struct ReferenceView<'a> {
    #[serde(
        rename = "ram:IssuerAssignedID",
        skip_serializing_if = "Option::is_none"
    )]
    id: Option<&'a str>,
    #[serde(rename = "ram:URIID", skip_serializing_if = "Option::is_none")]
    uri: Option<&'a str>,
    #[serde(rename = "ram:LineID", skip_serializing_if = "Option::is_none")]
    line_id: Option<&'a str>,
    #[serde(rename = "ram:TypeCode", skip_serializing_if = "Option::is_none")]
    type_code: Option<&'static str>,
    #[serde(rename = "ram:Name", skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(
        rename = "ram:AttachmentBinaryObject",
        skip_serializing_if = "Option::is_none"
    )]
    attachment: Option<Attachment<'a>>,
    #[serde(
        rename = "ram:ReferenceTypeCode",
        skip_serializing_if = "Option::is_none"
    )]
    reference_type_code: Option<&'a str>,
}

impl<'a> ReferenceView<'a> {
    pub(super) fn id(
        id: &'a str,
        type_code: Option<&'static str>,
        scheme_id: Option<&'a str>,
    ) -> Self {
        Self {
            id: Some(id),
            uri: None,
            line_id: None,
            type_code,
            name: None,
            attachment: None,
            reference_type_code: scheme_id,
        }
    }
    pub(super) fn line(id: &'a str) -> Self {
        Self {
            id: None,
            uri: None,
            line_id: Some(id),
            type_code: None,
            name: None,
            attachment: None,
            reference_type_code: None,
        }
    }
    fn supporting(document: &SupportingDocument<'a>) -> Self {
        Self {
            id: Some(document.id),
            uri: document.uri,
            line_id: None,
            type_code: Some("916"),
            name: document.description,
            attachment: document.attachment.as_ref().map(|attachment| Attachment {
                mime: attachment.mime_code,
                filename: attachment.filename,
                data: STANDARD.encode(attachment.content),
            }),
            reference_type_code: None,
        }
    }
}
