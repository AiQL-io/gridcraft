//! New charts are drawn in the theme's colours, however they are made. (AiQL's fork: they had
//! chart style 1, which is drawn in greys.)

use gridcraft_engine::Session;
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Month", "Sales"], [1, 10], [2, 12], [3, 15], [4, 13], [5, 18], [6, 20]]}))
        .unwrap();
    s
}

/// Every chart in the workbook has the colours its theme gives.
fn assert_theme_colours(s: &Session) {
    let wb = &s.doc().unwrap().wb;
    let mut charts = 0;
    for (sheet, sh) in wb.sheets.iter().enumerate() {
        for chart in &sh.charts {
            let data = gridcraft_chart::resolve(wb, sheet, chart);
            let theme = gridcraft_chart::default_palette(&wb.theme, data.series.len().max(data.palette.len()));
            for (i, series) in data.series.iter().enumerate() {
                assert_eq!(series.color, theme[i], "series {i} of {:?}", chart.kind);
            }
            assert_eq!(data.palette, theme[..data.palette.len()], "points of {:?}", chart.kind);
            charts += 1;
        }
    }
    assert!(charts > 0, "no chart was made");
}

#[test]
fn inserted_charts_have_the_themes_colours() {
    for kind in ["column", "line", "pie"] {
        let mut s = session();
        s.execute("insert.chart", json!({"range": "A1:B7", "type": kind})).unwrap();
        assert_theme_colours(&s);
    }
}

#[test]
fn pivot_charts_have_the_themes_colours() {
    let mut s = session();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s.execute("insert.pivotTable", json!({"rows": ["Month"], "values": ["Sales"]})).unwrap();
    s.execute("insert.pivotChart", json!({})).unwrap();
    assert_theme_colours(&s);
}

#[test]
fn forecast_charts_have_the_themes_colours() {
    let mut s = session();
    s.execute("data.forecastSheet", json!({"range": "A1:B7"})).unwrap();
    assert_theme_colours(&s);
}
