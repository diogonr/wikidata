use wikidata::{Pid, consts};

#[test]
fn property_ids_and_legacy_aliases() {
    assert_eq!(consts::INSTANCE_OF, Pid(31));
    assert_eq!(consts::PLACE_OF_DEATH, Pid(20));
    assert_eq!(consts::DATE_OF_DEATH, Pid(570));
    assert_eq!(consts::PSEUDONYM, consts::PSUEDONYM);
    assert_eq!(consts::CAST_MEMBER, Pid(161));
    assert_eq!(consts::IMDB_ID, Pid(345));
    assert_eq!(consts::ISBN_13, Pid(212));
    assert_eq!(consts::P9064, Pid(9064));
    assert_eq!(consts::BING_MAPS_YPID, Pid(15060));
}
