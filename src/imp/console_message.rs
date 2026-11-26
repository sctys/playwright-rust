use crate::imp::{core::*, js_handle::JsHandle, prelude::*, utils::SourceLocation};

#[derive(Debug)]
pub(crate) struct ConsoleMessage {
    channel: ChannelOwner,
    location: SourceLocation,
    args: Vec<Weak<JsHandle>>,
}

impl ConsoleMessage {
    pub(crate) fn try_new(ctx: &Context, channel: ChannelOwner) -> Result<Self, Error> {
        #[derive(Deserialize)]
        struct De {
            location: SourceLocation,
            args: Vec<OnlyGuid>,
        }
        let De { location, args } = serde_json::from_value(channel.initializer.clone())?;
        // Console args are usually JSHandle, but sites that log DOM nodes
        // (e.g. console.log(element)) reference an ElementHandle guid instead.
        // Failing here would bubble ObjectNotFound up into Context::dispatch,
        // which tears down the entire connection, so skip any arg that is not a
        // live JSHandle rather than treating it as fatal.
        let args = args
            .iter()
            .filter_map(|OnlyGuid { guid }| match ctx.find_object(guid) {
                Some(RemoteWeak::JsHandle(x)) => Some(x),
                _ => None,
            })
            .collect::<Vec<_>>();
        Ok(Self {
            channel,
            location,
            args,
        })
    }

    pub(crate) fn r#type(&self) -> &str {
        self.channel()
            .initializer
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
    }

    pub(crate) fn text(&self) -> &str {
        self.channel()
            .initializer
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
    }

    pub(crate) fn location(&self) -> &SourceLocation {
        &self.location
    }

    pub(crate) fn args(&self) -> &[Weak<JsHandle>] {
        &self.args
    }
}

impl RemoteObject for ConsoleMessage {
    fn channel(&self) -> &ChannelOwner {
        &self.channel
    }
    fn channel_mut(&mut self) -> &mut ChannelOwner {
        &mut self.channel
    }
}
