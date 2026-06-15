#import "@preview/fletcher:0.5.8" as fletcher: diagram, edge, node
#import fletcher.shapes: ellipse
#import "./env.typ"

#let rel_to(to) = ((..coord) => (rel: coord.pos(), to: to))

#let xor(a, b) = (a and not b) or (b and not a)

#let entity(coord, name, weak: false, height: 3em, width: 8em, ..args) = node(
  coord,
  [#name],
  ..args,
  shape: "rect",
  name: "entity_"
    + if weak { "weak_" } else { "" }
    + (e => lower(e).replace(" ", "_"))(if type(name) == content {
      name.text
    } else { name }),
  height: height,
  width: width,
  extrude: if weak { (-1mm, 0pt) } else { 0pt },
)

#let attribute(
  coord,
  name,
  data_type: none,
  parent: none,
  key: false,
  height: 3em,
  width: 8em,
  ..args,
) = node(
  coord,
  [#(if key { underline } else { e => e })(name)],
  ..args,
  shape: ellipse,
  name: "attribute_"
    + (e => lower(e).replace(" ", "_"))(if type(name) == content {
      name.text
    } else { name })
    + if parent != none { "_for_" + lower(parent) } else { "" },
  inset: 1em,
  height: height,
  width: width,
  stroke: (
    paint: if data_type == none {
      env.theme.attribute_type_color.default
    } else if data_type == "TEXT" {
      env.theme.attribute_type_color.text
    } else if data_type.starts-with("INT") {
      env.theme.attribute_type_color.integer
    } else if data_type.starts-with("BOOL") {
      env.theme.attribute_type_color.boolean
    } else {
      env.theme.attribute_type_color.default
    },
  ),
)

#let key_attribute = attribute.with(key: true)

#let relationship(
  coord,
  name,
  from: none,
  to: none,
  ratio: ("X", "X"),
  // weak: true,
  height: 4em,
  width: 4em,
  ..args,
) = {
  let from_entity_name = str(from).replace(regex("entity_(weak_)?"), "")
  let from_entity_is_weak = str(from).starts-with("entity_weak")
  let from_label = str(ratio.at(0))

  let to_entity_name = str(to).replace(regex("entity_(weak_)?"), "")
  let to_entity_is_weak = str(to).starts-with("entity_weak")
  let to_label = str(ratio.at(1))

  let weak = from_entity_is_weak or to_entity_is_weak

  let relationship_name = (
    "relationship_"
      + (e => lower(e).replace(" ", "_"))(if type(name) == content {
        name.text
      } else { name })
      + if from != none {
        "_from_" + from_entity_name
      } else { "" }
      + if from != none {
        "_to_" + to_entity_name
      } else { "" }
  )

  let relationship_node = node(
    coord,
    [#name],
    ..args,
    shape: fletcher.shapes.diamond,
    name: relationship_name,
    height: height,
    width: width,
    extrude: if weak { (-1mm, 0pt) } else { 0pt },
  )

  let from_edge = if from != none {
    edge(
      from,
      label(relationship_name),
      if from_entity_is_weak { "=" } else { "-" },
      label: from_label,
      label-pos: 100% - 1em,
    )
  } else { none }

  let to_edge = if to != none {
    edge(
      label(relationship_name),
      to,
      if to_entity_is_weak { "=" } else { "-" },
      // extrude: if to_entity_is_weak {(1mm, -1mm)} else {},
      label: to_label,
      label-pos: 1em,
    )
  } else { none }

  let relationship_set = (relationship_node, from_edge, to_edge).filter(e => (
    e != none
  ))

  // if relationship_set.len() == 1

  return relationship_set
}

#let specialization(
  coord,
  name: "d",
  from: none,
  to: (),
  // ratio: ("X", "X"),
  // weak: true,
  radius: 0.9em,
  ..args,
) = {
  let from_entity_name = str(from).replace(regex("entity_(weak_)?"), "")
  // let from_entity_is_weak = str(from).starts-with("entity_weak")
  // let from_label = str(ratio.at(0))

  // let to_entity_name = str(to).replace(regex("entity_(weak_)?"), "")
  // let to_entity_is_weak = str(to).starts-with("entity_weak")
  // let to_label = str(ratio.at(1))

  // let weak = from_entity_is_weak or to_entity_is_weak

  let specialization_name = (
    "specialization_"
      + (e => lower(e).replace(" ", "_"))(if type(name) == content {
        name.text
      } else { name })
      + if from != none {
        "_from_" + from_entity_name
      } else { "" }
    // + if from != none {
    //   "_to_" + to_entity_name
    // } else { "" }
  )

  let specialization_node = node(
    coord,
    [#name],
    ..args,
    shape: circle,
    name: specialization_name,
    radius: radius,
  )

  let from_edge = if from != none {
    edge(
      from,
      label(specialization_name),
    )
  } else { none }

  // let to_edge = if to != none {
  //   edge(
  //     label(relationship_name),
  //     to,
  //     if to_entity_is_weak { "=" } else { "-" },
  //     // extrude: if to_entity_is_weak {(1mm, -1mm)} else {},
  //     label: to_label,
  //     label-pos: 1em,
  //   )
  // } else { none }

  let to_edges = to
    .filter(e => e != none)
    .map(e => edge(
      label(specialization_name),
      e,
      // extrude: if to_entity_is_weak {(1mm, -1mm)} else {},
      label: text(
        sym.subset,
        size: 2.1em,
        bottom-edge: "baseline",
        top-edge: "x-height",
      ),
      label-side: center,
      label-fill: false,
      label-angle: left,
    ))

  let specialization_set = ((specialization_node, from_edge) + to_edges).filter(
    e => (
      e != none
    ),
  )

  // if relationship_set.len() == 1

  return specialization_set
}

// #let relationship = node.with(
//   shape: fletcher.shapes.diamond,
//   height: 4em,
//   width: 4em,
// )
