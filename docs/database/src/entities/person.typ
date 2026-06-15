#import "@preview/fletcher:0.5.8" as fletcher: edge
#import "../lib.typ": attribute, entity, rel_to

#let attribute = attribute.with(parent: "person")
#let key_attribute = attribute.with(key: true)

#let rel = rel_to(<entity_person>)

#let elements = (
  entity((-2, 10), "Person"),

  key_attribute(rel(-1, -1), "Person ID", data_type: "INT"),
  attribute(rel(1, -1), "First Name", data_type: "TEXT"),
  attribute(rel(-1, 0), "Middle Name", data_type: "TEXT"),
  attribute(rel(1, 0), "Last Name", data_type: "TEXT"),

  edge(<entity_person>, <attribute_person_id_for_person>),
  edge(<entity_person>, <attribute_first_name_for_person>),
  edge(<entity_person>, <attribute_middle_name_for_person>),
  edge(<entity_person>, <attribute_last_name_for_person>),
)
