use super::agreement::{PostalTradeAddress, ReferenceView};
use super::context_document::DateTimeString;
use serde::{Serialize, Serializer};

#[derive(Serialize, Clone, Debug)]
pub struct ApplicableHeaderTradeDelivery<'invoice> {
    /// BG-13
    #[serde(
        rename = "ram:ShipToTradeParty",
        skip_serializing_if = "Option::is_none"
    )]
    pub ship_to: Option<ShipTo<'invoice>>,
    #[serde(
        rename = "ram:ActualDeliverySupplyChainEvent",
        skip_serializing_if = "Option::is_none"
    )]
    pub actual_delivery_supply_chain_event: Option<ActualDeliverySupplyChainEvent<'invoice>>,
    /// BT-15
    #[serde(
        rename = "ram:ReceivingAdviceReferencedDocument",
        skip_serializing_if = "Option::is_none",
        serialize_with = "receiving_advice"
    )]
    pub receiving_advice_reference: Option<&'invoice str>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ActualDeliverySupplyChainEvent<'invoice> {
    #[serde(
        rename = "ram:OccurrenceDateTime",
        skip_serializing_if = "Option::is_none"
    )]
    pub occurrence_date_time: Option<OccurrenceDateTime<'invoice>>,
}

#[derive(Serialize, Clone, Debug)]
pub struct OccurrenceDateTime<'invoice> {
    #[serde(rename = "udt:DateTimeString")]
    pub actual_delivery_date: DateTimeString<'invoice>,
}

impl<'invoice> ApplicableHeaderTradeDelivery<'invoice> {
    pub fn new_with_event(occurrence_date_time: Option<DateTimeString<'invoice>>) -> Self {
        Self {
            ship_to: None,
            receiving_advice_reference: None,
            actual_delivery_supply_chain_event: if occurrence_date_time.is_some() {
                Some(ActualDeliverySupplyChainEvent {
                    occurrence_date_time: occurrence_date_time.map(|actual_delivery_date| {
                        OccurrenceDateTime {
                            actual_delivery_date,
                        }
                    }),
                })
            } else {
                None
            },
        }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct ShipTo<'a> {
    #[serde(rename = "ram:PostalTradeAddress")]
    pub address: PostalTradeAddress<'a>,
}

fn receiving_advice<S: Serializer>(id: &Option<&str>, serializer: S) -> Result<S::Ok, S::Error> {
    id.map(|id| ReferenceView::id(id, None, None))
        .serialize(serializer)
}
