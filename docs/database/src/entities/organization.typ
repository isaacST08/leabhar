#import "@preview/fletcher:0.5.8" as fletcher: edge
#import "../lib.typ": attribute, entity, rel_to

#let attribute = attribute.with(parent: "organization")
#let key_attribute = attribute.with(key: true)

#let rel = rel_to(<entity_organization>)

#let elements = (
  entity((1, 8), "Organization"),

  key_attribute(rel(1, 0), "Organization ID", data_type: "INT"),
  attribute(rel(1, 1), "Name", data_type: "TEXT"),
  attribute(rel(0, 1), "Location", data_type: "TEXT"),

  edge(<entity_organization>, <attribute_organization_id_for_organization>),
  edge(<entity_organization>, <attribute_name_for_organization>),
  edge(<entity_organization>, <attribute_location_for_organization>),
)
