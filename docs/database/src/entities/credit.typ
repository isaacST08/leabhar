#import "@preview/fletcher:0.5.8" as fletcher: edge
#import "../lib.typ": attribute, entity, rel_to

#let attribute = attribute.with(parent: "credit")
#let key_attribute = attribute.with(key: true)

#let rel = rel_to(<entity_weak_credit>)

#let elements = (
  entity((-2, 6), "Credit", weak: true),

  key_attribute(rel(-1, -1), "Credit ID", data_type: "INT"),
  attribute(rel(-1, 0), "Role", data_type: "TEXT"),
  // attribute((3, 11), "Person ID", data_type: "INT"),
  // attribute((4, 11), "Bookmark ID", data_type: "INT"),

  edge(<entity_weak_credit>, <attribute_credit_id_for_credit>),
  edge(<entity_weak_credit>, <attribute_role_for_credit>),
  // edge(<entity_weak_credit>, <attribute_person_id_for_credit>),
  // edge(<entity_weak_credit>, <attribute_bookmark_id_for_credit>),
)
