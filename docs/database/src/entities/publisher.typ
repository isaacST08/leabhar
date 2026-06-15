#import "@preview/fletcher:0.5.8" as fletcher: edge
#import "../lib.typ": attribute, entity, key_attribute

#let attribute = attribute.with(parent: "organization")
#let key_attribute = attribute.with(key: true)

#let elements = (
  entity((-1, 6), "Publisher", weak: true),

  // key_attribute((5, 12), "Organization ID", data_type: "INT"),
  // attribute((6, 12), "Name", data_type: "TEXT"),
  // attribute((7, 12), "Location", data_type: "TEXT"),
  //
  // edge(<entity_organization>, <attribute_organization_id_for_organization>),
  // edge(<entity_organization>, <attribute_name_for_organization>),
  // edge(<entity_organization>, <attribute_location_for_organization>),
)
