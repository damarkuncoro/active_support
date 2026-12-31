use active_support_rs::prelude::*;

#[test]
fn str_inflections_validation() {
    assert_eq!("post".pluralize(), "posts");
    assert_eq!("posts".singularize(), "post");
    assert_eq!("foo_bar".camelize(), "FooBar");
    assert_eq!("FooBar".underscore(), "foo_bar");
    assert_eq!("foo_bar".dasherize(), "foo-bar");
    assert_eq!("foo_bar".titleize(), "Foo Bar");
    assert_eq!("Admin::Post".demodulize(), "Post");
    assert_eq!("Admin::Post".deconstantize(), "Admin");
    assert_eq!("Foo Bar".parameterize("-"), "foo-bar");
    assert_eq!("Foo Bar".parameterize_default(), "foo-bar");
    assert_eq!("egg_and_ham".classify(), "EggAndHam");
    assert_eq!("employee_salary".humanize(), "Employee salary");
    assert_eq!("Message".foreign_key(true), "message_id");
    assert_eq!("Message".foreign_key(false), "messageid");
    assert_eq!("1".ordinalize(), "1st");
    assert_eq!("2".ordinalize(), "2nd");
    assert_eq!("3".ordinalize(), "3rd");
    assert_eq!("4".ordinalize(), "4th");
    assert_eq!("11".ordinalize(), "11th");
    assert_eq!("foo  bar".squish(), "foo bar");
    assert_eq!("hello world".truncate(8), "hello...");
    assert_eq!("hello world".truncate_with_omission(8, "~"), "hello w~");
    assert_eq!("one two three".truncate_words(2), "one two...");
    assert_eq!(
        "one two three".truncate_words_with_omission(2, "~"),
        "one two~"
    );
    assert_eq!("aabbcc".remove("bb"), "aacc");
    assert_eq!("hi".indent(1), "  hi");
    assert_eq!("hi".indent_with(2, ">"), ">>hi");
    assert_eq!("abc".at(1), Some("b".to_string()));
    assert_eq!("abc".at(-1), Some("c".to_string()));
    assert_eq!("abc".at(10), None);
    assert_eq!("abc".from(1), "bc");
    assert_eq!("abc".from(-1), "c");
    assert_eq!("abc".to(1), "ab");
    assert_eq!("abc".to(-2), "ab");
    assert_eq!("abcde".first(2), "ab");
    assert_eq!("abcde".last(2), "de");
    let heredoc = "  a\n  b";
    assert_eq!(heredoc.strip_heredoc(), "a\nb");
    assert_eq!("foo_bar".camelize_lower(), "fooBar");
    assert_eq!("foo_bar".camelize_with_first(false), "fooBar");
}

#[test]
fn rails_inflections_examples() {
    // pluralize
    assert_eq!("person".pluralize(), "people");
    assert_eq!("man".pluralize(), "men");
    assert_eq!("child".pluralize(), "children");
    assert_eq!("tooth".pluralize(), "tooths");
    assert_eq!("foot".pluralize(), "foots");
    assert_eq!("mouse".pluralize(), "mice");
    assert_eq!("goose".pluralize(), "gooses");
    assert_eq!("ox".pluralize(), "oxen");
    assert_eq!("leaf".pluralize(), "leaves");
    assert_eq!("life".pluralize(), "lives");
    assert_eq!("knife".pluralize(), "knives");
    assert_eq!("wife".pluralize(), "wives");
    assert_eq!("half".pluralize(), "halves");
    assert_eq!("self".pluralize(), "selves");
    assert_eq!("elf".pluralize(), "elves");
    assert_eq!("loaf".pluralize(), "loafs");
    assert_eq!("potato".pluralize(), "potatos");
    assert_eq!("tomato".pluralize(), "tomatoes");
    assert_eq!("cactus".pluralize(), "cactus");
    assert_eq!("focus".pluralize(), "focus");
    assert_eq!("fungus".pluralize(), "fungus");
    assert_eq!("nucleus".pluralize(), "nucleus");
    assert_eq!("syllabus".pluralize(), "syllabuses");
    assert_eq!("analysis".pluralize(), "analyses");
    assert_eq!("diagnosis".pluralize(), "diagnoses");
    assert_eq!("oasis".pluralize(), "oases");
    assert_eq!("thesis".pluralize(), "theses");
    assert_eq!("crisis".pluralize(), "crises");
    assert_eq!("phenomenon".pluralize(), "phenomenons");
    assert_eq!("criterion".pluralize(), "criterions");
    assert_eq!("datum".pluralize(), "data");
    assert_eq!("medium".pluralize(), "media");
    assert_eq!("bus".pluralize(), "buses");
    assert_eq!("alias".pluralize(), "aliases");
    assert_eq!("status".pluralize(), "statuses");
    assert_eq!("octopus".pluralize(), "octopi");
    assert_eq!("virus".pluralize(), "viri");
    assert_eq!("axis".pluralize(), "axes");
    assert_eq!("hive".pluralize(), "hives");
    assert_eq!("hero".pluralize(), "heros");
    assert_eq!("echo".pluralize(), "echos");
    assert_eq!("church".pluralize(), "churches");
    assert_eq!("dish".pluralize(), "dishes");
    assert_eq!("box".pluralize(), "boxes");
    assert_eq!("quiz".pluralize(), "quizzes");
    assert_eq!("category".pluralize(), "categories");
    assert_eq!("city".pluralize(), "cities");
    assert_eq!("boy".pluralize(), "boys");
    assert_eq!("roof".pluralize(), "roofs");
    assert_eq!("safe".pluralize(), "saves");
    assert_eq!("leaf".pluralize(), "leaves");
    assert_eq!("leaves".singularize(), "leaf");
    assert_eq!("criteria".singularize(), "criterion");
    assert_eq!("California".singularize(), "California");
    assert_eq!("woman".pluralize(), "women");
    assert_eq!("women".singularize(), "woman");
    assert_eq!("superman".pluralize(), "supermen");
    assert_eq!("salesperson".pluralize(), "salespeople");
}

#[test]
fn inflections_extra_helpers() {
    assert_eq!("1".ordinal(), "st");
    assert_eq!("2".ordinal(), "nd");
    assert_eq!("3".ordinal(), "rd");
    assert_eq!("11".ordinal(), "th");
    assert_eq!("-1001".ordinal(), "st");
    assert_eq!("abc".ordinal(), "");

    assert_eq!("what a lovely day".upcase_first(), "What a lovely day");
    assert_eq!("W".upcase_first(), "W");
    assert_eq!("".upcase_first(), "");

    assert_eq!(
        "If they enjoyed The Matrix".downcase_first(),
        "if they enjoyed The Matrix"
    );
    assert_eq!("I".downcase_first(), "i");
    assert_eq!("".downcase_first(), "");

    assert_eq!("Ærøskøbing".transliterate("?"), "AEroskobing");
    assert_eq!("café résumé naïve".transliterate("?"), "cafe resume naive");
    assert_eq!("Straße".transliterate("?"), "Strasse");
    assert_eq!("hello 中".transliterate("?"), "hello ?");
}
