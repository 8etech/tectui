// SPDX-License-Identifier: MPL-2.0
//! Portable built-in widget metadata shared by validation and future consumers.

use crate::model::{BindingMode, ValueType};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyType {
    Text,
    Bool,
    Length,
    Color,
    Resource,
    LabelId,
}

impl PropertyType {
    pub(crate) fn application_type(self) -> Option<ValueType> {
        match self {
            Self::Text => Some(ValueType::String),
            Self::Bool => Some(ValueType::Bool),
            _ => None,
        }
    }
}

/// Default values for literal widget properties. Reference properties may have no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultValue {
    Text(&'static str),
    Bool(bool),
    Integer(i64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingSupport {
    None,
    OneWay,
    TwoWay,
}

impl BindingSupport {
    pub fn allows(self, mode: BindingMode) -> bool {
        matches!(
            (self, mode),
            (Self::OneWay, BindingMode::OneWay) | (Self::TwoWay, _)
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PropertySchema {
    pub id: &'static str,
    pub label: &'static str,
    pub kind: PropertyType,
    pub default: Option<DefaultValue>,
    pub binding: BindingSupport,
}

#[derive(Clone, Copy, Debug)]
pub struct EventField {
    pub id: &'static str,
    pub kind: ValueType,
}

#[derive(Clone, Copy, Debug)]
pub struct EventSchema {
    pub id: &'static str,
    pub label: &'static str,
    pub fields: &'static [EventField],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildPolicy {
    /// Zero or one Row or Column.
    Window,
    /// Any number of non-Window built-ins.
    Linear,
    None,
}

#[derive(Clone, Copy, Debug)]
pub struct WidgetSchema {
    pub id: &'static str,
    pub label: &'static str,
    pub category: &'static str,
    pub children: ChildPolicy,
    /// Padding, gap and alignment apply only to linear containers.
    pub linear_layout: bool,
    pub properties: &'static [PropertySchema],
    pub events: &'static [EventSchema],
}

impl WidgetSchema {
    pub fn property(&self, id: &str) -> Option<&PropertySchema> {
        self.properties.iter().find(|property| property.id == id)
    }

    pub fn event(&self, id: &str) -> Option<&EventSchema> {
        self.events.iter().find(|event| event.id == id)
    }
}

pub fn widget(id: &str) -> Option<&'static WidgetSchema> {
    BUILT_INS.iter().find(|schema| schema.id == id)
}

const fn property(
    id: &'static str,
    label: &'static str,
    kind: PropertyType,
    default: Option<DefaultValue>,
    binding: BindingSupport,
) -> PropertySchema {
    PropertySchema {
        id,
        label,
        kind,
        default,
        binding,
    }
}

const TEXT: PropertySchema = property(
    "text",
    "Text",
    PropertyType::Text,
    Some(DefaultValue::Text("")),
    BindingSupport::OneWay,
);
const COLOR: PropertySchema = property(
    "color",
    "Text color",
    PropertyType::Color,
    None,
    BindingSupport::None,
);
const BACKGROUND: PropertySchema = property(
    "background",
    "Background color",
    PropertyType::Color,
    None,
    BindingSupport::None,
);

pub static BUILT_INS: &[WidgetSchema] = &[
    WidgetSchema {
        id: "Window",
        label: "Window",
        category: "Layout",
        children: ChildPolicy::Window,
        linear_layout: false,
        properties: &[
            property(
                "title",
                "Title",
                PropertyType::Text,
                Some(DefaultValue::Text("")),
                BindingSupport::OneWay,
            ),
            property(
                "width",
                "Initial width",
                PropertyType::Length,
                Some(DefaultValue::Integer(480)),
                BindingSupport::None,
            ),
            property(
                "height",
                "Initial height",
                PropertyType::Length,
                Some(DefaultValue::Integer(320)),
                BindingSupport::None,
            ),
            property(
                "icon",
                "Icon resource",
                PropertyType::Resource,
                None,
                BindingSupport::None,
            ),
            BACKGROUND,
        ],
        events: &[],
    },
    WidgetSchema {
        id: "Row",
        label: "Row",
        category: "Layout",
        children: ChildPolicy::Linear,
        linear_layout: true,
        properties: &[BACKGROUND],
        events: &[],
    },
    WidgetSchema {
        id: "Column",
        label: "Column",
        category: "Layout",
        children: ChildPolicy::Linear,
        linear_layout: true,
        properties: &[BACKGROUND],
        events: &[],
    },
    WidgetSchema {
        id: "Label",
        label: "Label",
        category: "Display",
        children: ChildPolicy::None,
        linear_layout: false,
        properties: &[TEXT, COLOR],
        events: &[],
    },
    WidgetSchema {
        id: "Button",
        label: "Button",
        category: "Input",
        children: ChildPolicy::None,
        linear_layout: false,
        properties: &[TEXT, COLOR],
        events: &[EventSchema {
            id: "clicked",
            label: "Clicked",
            fields: &[],
        }],
    },
    WidgetSchema {
        id: "TextInput",
        label: "Text input",
        category: "Input",
        children: ChildPolicy::None,
        linear_layout: false,
        properties: &[
            property(
                "value",
                "Value",
                PropertyType::Text,
                Some(DefaultValue::Text("")),
                BindingSupport::TwoWay,
            ),
            property(
                "placeholder",
                "Placeholder",
                PropertyType::Text,
                Some(DefaultValue::Text("")),
                BindingSupport::OneWay,
            ),
            property(
                "labelled_by",
                "Accessible label node",
                PropertyType::LabelId,
                None,
                BindingSupport::None,
            ),
            COLOR,
        ],
        events: &[EventSchema {
            id: "changed",
            label: "Changed",
            fields: &[EventField {
                id: "value",
                kind: ValueType::String,
            }],
        }],
    },
    WidgetSchema {
        id: "Checkbox",
        label: "Checkbox",
        category: "Input",
        children: ChildPolicy::None,
        linear_layout: false,
        properties: &[
            TEXT,
            property(
                "checked",
                "Checked",
                PropertyType::Bool,
                Some(DefaultValue::Bool(false)),
                BindingSupport::TwoWay,
            ),
        ],
        events: &[EventSchema {
            id: "changed",
            label: "Changed",
            fields: &[EventField {
                id: "checked",
                kind: ValueType::Bool,
            }],
        }],
    },
];
