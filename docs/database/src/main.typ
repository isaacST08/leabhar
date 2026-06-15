#import "@preview/fletcher:0.5.8" as fletcher: diagram, edge, node
#import fletcher.shapes: ellipse
#import "./lib.typ": attribute, entity, relationship, specialization
#import "./entities/default.typ" as entities

// **=========================================**
// ||          <<<<< VARIABLES >>>>>          ||
// **=========================================**

#let page_size = "a3"

#let info_cell_height = 2.25em


// **=====================================**
// ||          <<<<< SETUP >>>>>          ||
// **=====================================**

#set page(paper: page_size, margin: 1cm)

// **=======================================**
// ||          <<<<< DIAGRAM >>>>>          ||
// **=======================================**


#let eer_diagram() = diagram(
  node-stroke: 1pt,
  // cell-size: 8em,

  ..entities.archive,
  ..entities.bookmark,
  ..entities.credit,
  ..entities.organization,
  ..entities.person,
  ..entities.publisher,

  ..relationship(
    (-2, 4),
    "Attributes",
    from: <entity_bookmark>,
    to: <entity_weak_credit>,
    ratio: ("M", "N"),
  ),

  ..relationship(
    (-2, 8),
    "For",
    from: <entity_weak_credit>,
    to: <entity_person>,
    ratio: ("N", 1),
  ),

  ..relationship(
    (1, 4),
    "Has",
    from: <entity_bookmark>,
    to: <entity_organization>,
    ratio: ("N", "0:1"),
  ),

  ..relationship(
    (0, 4),
    "Has",
    from: <entity_bookmark>,
    to: <entity_weak_archive>,
    ratio: ("N", "0:1"),
  ),

  ..relationship(
    (-1, 4),
    "Has",
    from: <entity_bookmark>,
    to: <entity_weak_publisher>,
    ratio: ("N", "0:1"),
  ),

  ..specialization(
    (rel: (-1, 0), to: <entity_organization>),
    from: <entity_organization>,
    to: (<entity_weak_archive>, <entity_weak_publisher>),
  ),
)




// **=========================================**
// ||          <<<<< META DATA >>>>>          ||
// **=========================================**

#let info_cell(name, content, ..args) = table.cell(
  [
    #if name != none { place(top + left, text(size: 0.5em, [#name:])) }

    #align(center + horizon, move(
      dy: if name != none { 0.20em } else { 0em },
      [#content],
    ))
  ],
  ..args,
)


#let drawing_info() = [

  #set text(size: 1.2em)

  #table(
    columns: (auto, 11em, 11em, 9em, 2em, 2em, 2em),
    rows: info_cell_height,
    inset: 2pt,

    info_cell(
      "LEGEND",
      box(inset: (x: 2mm))[
        #set text(size: 1em / 1.2)
        #diagram(
          cell-size: 0.5mm,
          spacing: 4mm,
          attribute((0, 0), "Text", data_type: "TEXT"),
          attribute((0, 1), "Integer", data_type: "INTEGER"),
          attribute((0, 2), "Boolean", data_type: "BOOLEAN"),
        )
      ],
      rowspan: 5,
    ),

    info_cell("CLIENT", none, rowspan: 2),
    info_cell(none, none, rowspan: 2),
    info_cell("PROJECT", "Leabhar", colspan: 4),

    info_cell("TITLE", "Leabhar Database EER Diagram", rowspan: 3, colspan: 4),

    info_cell("DESIGNED BY", "I. Shiells Thomas"),
    info_cell("DRAFTED BY", "I. Shiells Thomas"),
    info_cell("PREPARED BY", "I. Shiells Thomas"),
    info_cell("CHECKED BY", none),
    info_cell("SCALE", "N.T.S."),
    info_cell("DATE", "2026-06-14"),

    info_cell("DRAWING No.", "Leabhar_DB_EERD"),
    info_cell("SHEET", 1),
    info_cell("SIZE", upper(page_size)),
    info_cell("REV.", 2),
  )


]

// **====================================**
// ||          <<<<< MAIN >>>>>          ||
// **====================================**

#rect(
  width: 100%,
  height: 100%,
  inset: 0pt,
  stroke: 2pt,
  grid(
    columns: 1fr,
    rows: (1fr, auto),
    align: (x, y) => if y == 0 { center + horizon } else { bottom + right },

    eer_diagram(),

    drawing_info(),
  ),
)

