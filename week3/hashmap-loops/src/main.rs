use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::from([
        ("Structs", 90),
        ("Enums", 85),
        ("Vectors", 94),
        ("HashMaps", 88),
    ]);

    // Insert a default entry only if missing
    scores.entry("Iterators").or_insert(92);

    // Direct safe lookup by key
    match scores.get("HashMaps") {
        Some(score) => println!("Lookup -> HashMaps: {score}\n"),
        None => println!("Lookup -> HashMaps not found\n"),
    }

    // 1. Immutable `for` loop over (&K, &V) pairs without taking ownership
    println!("Initial scores:");
    for (topic, score) in &scores {
        println!("  {topic}: {score}");
    }

    // 2. Mutable `for` loop to apply a +3 bonus in place
    for score in scores.values_mut() {
        *score += 3;
    }

    println!("\nAfter +3 bonus:");
    for (topic, score) in &scores {
        println!("  {topic}: {score}");
    }

    // 3. `loop` expression returning the first topic that reached 95+
    let mut iter = scores.iter();
    let top_topic = loop {
        match iter.next() {
            Some((&topic, &score)) if score >= 95 => break Some((topic, score)),
            Some(_) => continue,
            None => break None,
        }
    };

    match top_topic {
        Some((topic, score)) => println!("\nFirst topic >= 95: {topic} ({score})"),
        None => println!("\nNo topic reached 95."),
    }
}
