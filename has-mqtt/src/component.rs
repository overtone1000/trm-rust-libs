use std::collections::HashMap;

use rumqttc::{AsyncClient, ClientError, Event};
use serde::{Deserialize, Serialize};

use crate::{mqtt_client::{EventHandlers, HASMQTTClient}, platform::{Component, binary_sensor::component::BinarySensor, empty::Empty, switch::{component::Switch, state::SwitchState}, text::component::Text}};


#[derive(Serialize)]
#[serde(untagged)]
pub enum HomeAssistantDeviceComponent
{
    Empty(Empty),
    Switch(Switch),
    Text(Text),
    BinarySensor(BinarySensor)
}

async fn configure_component<T:Component>(component:&T, has_client:&HASMQTTClient)->Result<Option<EventHandlers>,ClientError>
{
    match component.subscribe_future(&(has_client.get_client().lock().await.clone())).await
    {
        Ok(_) => (),
        Err(e) => return Err(e),
    };
    component.availability().set_availability(has_client, true);
    Ok(component.connect_handlers())
}

impl HomeAssistantDeviceComponent
{
    pub async fn connect(&self, has_client:&HASMQTTClient)->Result<Option<EventHandlers>,ClientError>
    {
        match self
        {
            HomeAssistantDeviceComponent::Empty(_) => Ok(None),
            HomeAssistantDeviceComponent::Switch(component) => {configure_component(component,has_client).await},
            HomeAssistantDeviceComponent::Text(component) => {configure_component(component,has_client).await},
            HomeAssistantDeviceComponent::BinarySensor(component) => {configure_component(component,has_client).await},
        }
    }
}

