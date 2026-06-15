#import "@preview/fletcher:0.5.8" as fletcher: edge
#import "../lib.typ": attribute, entity, key_attribute, rel_to, xor

#let attribute = attribute.with(parent: "bookmark")
#let key_attribute = attribute.with(key: true)

#let rel = rel_to(<entity_bookmark>)

#let serial_num_attr(coord, ..args) = attribute(
  rel_to(<attribute_serial-number_for_bookmark>)(..coord),
  ..args,
  data_type: "TEXT",
)

#let arc_maker(
  target_point: (1, 1),
  curve_coeff: 0,
  angle_offset: 0deg,
  count: 3,
  flip: false,
) = {
  let target_point_dst = calc.sqrt(target_point.map(e => calc.pow(e, 2)).sum())
  let target_angle = calc.atan(target_point.at(1) / target_point.at(0))

  let angle_adjuster = (
    i => (
      angle_offset
        - (
          (1 - 2 * int(xor(i > 0, flip)))
            * calc.pow(calc.abs(i) / count, 0.84)
            * target_angle
        )
    )
  )

  return (
    i => (
      // 180deg + 78deg * (1 - 2 * int(i < 0)) * calc.pow(calc.abs(calc.sin(i / 3 * calc.pi / 3.9)), 1.09),
      angle_adjuster(i),

      // 11.5em + 3.0em * calc.abs(calc.sin(calc.pow(calc.abs(i) / 3, 2.4) * calc.pi / 2)),
      (target_point_dst + curve_coeff * calc.cos(target_angle.rad()))
        / (1 + curve_coeff * calc.pow(calc.cos(angle_adjuster(i)), 2)),
    )
  )
}

#let serial_number_arc = arc_maker(
  target_point: (1, 2),
  curve_coeff: 0.7,
  angle_offset: 180deg,
  count: 3,
  flip: true,
)
#let top_arc = arc_maker(
  target_point: (2, -2.4),
  curve_coeff: 0.7,
  angle_offset: -90deg,
  count: 3,
  flip: true,
)
#let arc1 = 6.4
#let arc2 = 7

// #let target_point = (1, 2)
// #let target_point_dst = calc.sqrt(target_point.map(e => calc.pow(e, 2)).sum())
// #let target_angle = calc.atan(target_point.at(1) / target_point.at(0))
// #let curve_coeff = 0.7

#let adj_arc(angle, radius) = rel(angle, radius)


#let elements = (
  // **======================================**
  // ||          <<<<< ENTITY >>>>>          ||
  // **======================================**

  entity((-0.0, 0), "Bookmark"),

  // **==========================================**
  // ||          <<<<< ATTRIBUTES >>>>>          ||
  // **==========================================**

  key_attribute(rel(0, -3.3), "Bookmark ID", data_type: "INT"),
  attribute(rel(-1.06, -3.43), "Name", data_type: "TEXT"),
  attribute(rel(1.6, -2.95), "Media Type", data_type: "TEXT"),
  attribute(rel(-0.5, -3.85), "Title", data_type: "TEXT"),
  attribute(rel(1.8, 3.55), "Language", data_type: "TEXT"),
  attribute(rel(0.5, -3.85), "Date", data_type: "TEXT"),
  attribute(rel(1.06, -3.43), "Date Accessed", data_type: "TEXT"),
  attribute(rel(2, -2.4), "Abstract", data_type: "TEXT"),
  attribute(rel(2, 1.2), "Genre", data_type: "TEXT"),
  attribute(rel(2, 0.6), "Call Number", data_type: "TEXT"),
  attribute(rel(2, -1.8), "Location", data_type: "TEXT"),
  attribute(rel(2, -1.2), "Issue", data_type: "TEXT"),
  attribute(rel(-1.6, -2.95), "Volume", data_type: "TEXT"),
  attribute(rel(-2, -2.4), "Volume Total", data_type: "INT"),
  attribute(rel(2, -0.6), "Chapter", data_type: "TEXT"),
  attribute(rel(2, 0), "Edition", data_type: "TEXT"),
  attribute(rel(-2, -1.8), "Page Range", data_type: "TEXT"),
  attribute(rel(-2, -1.2), "Page Total", data_type: "INT"),
  attribute(rel(2, 1.8), "Time Range", data_type: "TEXT"),
  attribute(rel(2, 2.4), "Runtime", data_type: "TEXT"),
  // attribute(rel(6, 6), "Publisher ID", data_type: "INT"),
  // attribute((2, 7), "Organization ID", data_type: "INT"),
  // attribute((3, 7), "Archive ID", data_type: "INT"),
  attribute(rel(-2, 1), "Parent ID", data_type: "INT"),

  attribute(rel(-2, 0), "Serial-Number"), // TODO: Make composite.
  ..("DOI", "ISBN", "ISSN", "PMID", "PMCID", "ARXIV", "Serial")
    .enumerate(start: -3)
    // .map(((i, e)) => serial_num_attr((180deg + 22deg * i + (1 - 2 * int(i > 0)) * 1deg * calc.pow(calc.abs(i), 2), 1.5 + 0.1 * calc.pow(calc.abs(i), 2.0) ), e)),
    .map(((i, e)) => serial_num_attr(
      // (
      //   r => (
      //     // 180deg + 78deg * (1 - 2 * int(i < 0)) * calc.pow(calc.abs(calc.sin(i / 3 * calc.pi / 3.9)), 1.09),
      //     180deg - r,
      //
      //     // 11.5em + 3.0em * calc.abs(calc.sin(calc.pow(calc.abs(i) / 3, 2.4) * calc.pi / 2)),
      //     (target_point_dst + curve_coeff * calc.cos(target_angle.rad()))
      //       / (1 + curve_coeff * calc.pow(calc.cos(r), 2)),
      //   )
      // )((1 - 2 * int(i > 0)) * calc.pow(calc.abs(i) / 3, 0.84) * target_angle),
      serial_number_arc(i),
      e,
    )),
  // serial_num_attr((-1, -2), "DOI"),
  // serial_num_attr((224deg, 1.8), "ISBN"),
  // serial_num_attr((202deg, 1.55), "ISSN"),
  // serial_num_attr((180deg, 1.5), "PMID"),
  // serial_num_attr((158deg, 1.55), "PMCID"),
  // serial_num_attr((144deg, 1.8), "ARXIV"),
  // serial_num_attr((126deg, 2.1), "Serial"),

  attribute(rel(-2, 1.6), "URL", data_type: "TEXT"),
  attribute(rel(-2, 2.2), "Download Copy", data_type: "BOOLEAN"),
  attribute(rel(-2, 2.8), "Download Path", data_type: "TEXT"),
  attribute(rel(2, 3), "Note", data_type: "TEXT"),

  // **=====================================**
  // ||          <<<<< EDGES >>>>>          ||
  // **=====================================**

  edge(<entity_bookmark>, <attribute_bookmark_id_for_bookmark>),
  edge(<entity_bookmark>, <attribute_name_for_bookmark>),
  edge(<entity_bookmark>, <attribute_media_type_for_bookmark>),
  edge(<entity_bookmark>, <attribute_title_for_bookmark>),
  edge(<entity_bookmark>, <attribute_language_for_bookmark>),
  edge(<entity_bookmark>, <attribute_date_for_bookmark>),
  edge(<entity_bookmark>, <attribute_date_accessed_for_bookmark>),
  edge(<entity_bookmark>, <attribute_abstract_for_bookmark>),
  edge(<entity_bookmark>, <attribute_genre_for_bookmark>),
  edge(<entity_bookmark>, <attribute_call_number_for_bookmark>),
  edge(<entity_bookmark>, <attribute_location_for_bookmark>),
  edge(<entity_bookmark>, <attribute_issue_for_bookmark>),
  edge(<entity_bookmark>, <attribute_volume_for_bookmark>),
  edge(<entity_bookmark>, <attribute_volume_total_for_bookmark>),
  edge(<entity_bookmark>, <attribute_chapter_for_bookmark>),
  edge(<entity_bookmark>, <attribute_edition_for_bookmark>),
  edge(<entity_bookmark>, <attribute_page_range_for_bookmark>),
  edge(<entity_bookmark>, <attribute_page_total_for_bookmark>),
  edge(<entity_bookmark>, <attribute_time_range_for_bookmark>),
  edge(<entity_bookmark>, <attribute_runtime_for_bookmark>),
  // edge(<entity_bookmark>, <attribute_publisher_id_for_bookmark>),
  // edge(<entity_bookmark>, <attribute_organization_id_for_bookmark>),
  // edge(<entity_bookmark>, <attribute_archive_id_for_bookmark>),
  edge(<entity_bookmark>, <attribute_parent_id_for_bookmark>),

  edge(<entity_bookmark>, <attribute_serial-number_for_bookmark>),
  edge(<attribute_serial-number_for_bookmark>, <attribute_doi_for_bookmark>),
  edge(<attribute_serial-number_for_bookmark>, <attribute_isbn_for_bookmark>),
  edge(<attribute_serial-number_for_bookmark>, <attribute_issn_for_bookmark>),
  edge(<attribute_serial-number_for_bookmark>, <attribute_pmid_for_bookmark>),
  edge(<attribute_serial-number_for_bookmark>, <attribute_pmcid_for_bookmark>),
  edge(<attribute_serial-number_for_bookmark>, <attribute_arxiv_for_bookmark>),
  edge(<attribute_serial-number_for_bookmark>, <attribute_serial_for_bookmark>),

  edge(<entity_bookmark>, <attribute_url_for_bookmark>),
  edge(<entity_bookmark>, <attribute_download_copy_for_bookmark>),
  edge(<entity_bookmark>, <attribute_download_path_for_bookmark>),
  edge(<entity_bookmark>, <attribute_note_for_bookmark>),
)
