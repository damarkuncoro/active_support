use active_support_rs::prelude::*;

fn main() {
    println!("pluralize: {}", "post".pluralize());
    println!("singularize: {}", "posts".singularize());
    println!("camelize: {}", "foo_bar".camelize());
    println!("underscore: {}", "FooBar".underscore());
    println!("humanize: {}", "employee_salary".humanize());
    println!("titleize: {}", "man from the boondocks".titleize());
    println!("upcase_first: {}", "what a lovely day".upcase_first());
    println!(
        "downcase_first: {}",
        "If they enjoyed The Matrix".downcase_first()
    );

    println!("squish: {}", "  foo   bar  ".squish());
    println!("truncate: {}", "hello world".truncate(8));
    println!(
        "truncate_words: {}",
        "hello brave new world".truncate_words(2)
    );
    println!("remove: {}", "hello world".remove("l"));
    println!("first: {}", "hello".first(2));
    println!("last: {}", "hello".last(2));
}
