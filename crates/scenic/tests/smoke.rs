use scenic::{parse, write, Blob};
#[test]
fn roundtrip() -> scenic::Result<()> {
    let doc = parse("#scenic 1.0\ndef Document \"D\" { def Scene \"S\" { point2f[] points = [(1, 2)] } }")?;
    assert_eq!(parse(&write(&doc))?, doc);
    assert!(doc.find("/D/S").is_some());
    Ok(())
}
#[test]
fn blob_roundtrip() -> scenic::Result<()> {
    let points = [[1.0, 2.0], [-3.0, 4.0]];
    let blob = Blob::from_points(&points);
    assert_eq!(Blob::decode(blob.layout.clone(), blob.count, &blob.encode())?.points()?, points);
    Ok(())
}
