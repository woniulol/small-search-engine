use std::collections::HashMap;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
// use std::process::exit;
use xml::reader::EventReader;
use xml::reader::XmlEvent;

use serde_json::{self};

#[derive(Debug)]
struct Lexer<'a> {
    content: &'a [char],
}

impl<'a> Lexer<'a> {
    fn new(content: &'a [char]) -> Self {
        Self { content }
    }

    fn trim_left(&mut self) {
        while self.content.len() > 0 && self.content[0].is_whitespace() {
            self.content = &self.content[1..]
        }
    }

    fn chop(&mut self, n: usize) -> &'a [char] {
        let token = &self.content[0..n];
        self.content = &self.content[n..];
        token
    }

    fn chop_while<P>(&mut self, mut predicate: P) -> &'a [char]
    where
        P: FnMut(&char) -> bool,
    {
        let mut n = 0;
        while n < self.content.len() && predicate(&self.content[n]) {
            n += 1;
        }
        self.chop(n)
    }

    fn next_token(&mut self) -> Option<&'a [char]> {
        self.trim_left();
        if self.content.len() == 0 {
            return None;
        }

        if self.content[0].is_numeric() {
            return Some(self.chop_while(|x| x.is_numeric()));
        }

        if self.content[0].is_alphabetic() {
            return Some(self.chop_while(|x| x.is_alphanumeric()));
        }

        Some(self.chop(1))
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = &'a [char];

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

fn index_document(_doc_content: &str) -> HashMap<String, usize> {
    todo!("not implemented");
}

fn read_entire_xml_file<P: AsRef<Path>>(fp: P) -> io::Result<String> {
    let file = File::open(fp)?;
    let reader = EventReader::new(file);

    let mut content = String::new();
    for event in reader.into_iter() {
        if let XmlEvent::Characters(text) = event.expect("TODO") {
            content.push_str(&text);
            content.push(' ');
        }
    }
    Ok(content)
}

type TermFreq = HashMap<String, usize>;
type TermFreqIndex = HashMap<PathBuf, TermFreq>;

fn main() -> io::Result<()> {
    let index_fp = "./index.json";
    let index_file = File::open(&index_fp).unwrap();
    let tf_index: TermFreqIndex = serde_json::from_reader(index_file).unwrap();
    println!("{index_fp} contains {count} files", count = tf_index.len());
    Ok(())
}

fn main2() {
    let dir_path = "./docs.gl/gl4";
    let dir = fs::read_dir(dir_path).unwrap();
    // let top_n = 20;
    let mut tf_index = TermFreqIndex::new();

    for file in dir {
        let file_path = file.unwrap().path();
        println!("Indexing {file_path:?} ... ");

        let content = read_entire_xml_file(&file_path)
            .unwrap()
            .chars()
            .collect::<Vec<_>>();

        let mut tf = HashMap::<String, usize>::new();
        for token in Lexer::new(&content) {
            let term = token
                .iter()
                .map(|x| x.to_ascii_uppercase())
                .collect::<String>();

            if let Some(freq) = tf.get_mut(&term) {
                *freq += 1;
            } else {
                tf.insert(term, 1);
            };
        }

        tf_index.insert(file_path, tf);
    }

    let index_path = "./index.json";
    println!("Saving index to {index_path} ... ");
    let index_file = File::create(&index_path).unwrap();
    serde_json::to_writer_pretty(index_file, &tf_index).expect("works ok");

    // for (path, tf) in tf_index {
    //     println!("{path:?} has {count} unique tokens", count = tf.len())
    // }
}
