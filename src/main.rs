use std::fs::File;
use std::io::{self, BufRead};
use serde::Serialize;
use csv::Writer;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// 入力ファイル（SRT）
    input: String,

    /// 出力ファイル（CSV） ※省略すると `<入力ファイル名>.csv`
    #[arg(short, long)]
    output: Option<String>,
}

struct FileBlock {
    no: usize,
    time_range: String,
    text: String,
}

// SRT ファイルを読み込んでパースする関数
fn parse_file(file_path: &str) -> Vec<FileBlock> {
    let file = File::open(file_path).expect("file not found");

    let reader = io::BufReader::new(&file);

    let lines = reader.lines();
    let mut blocks: Vec<FileBlock> = Vec::new();

    let mut no = 0;
    let mut time_range = String::new();
    let mut text = String::new();
    for line in lines {
        let line = line.expect("line not found");
        if line.is_empty() {
            blocks.push(FileBlock {
                no: no,
                time_range: time_range,
                text: text,
            });
            no = 0;
            time_range = String::new();
            text = String::new();
        } else if no == 0 {
            no = line.parse().expect("could not parse no");
        } else if time_range.is_empty() {
            time_range = line;
        } else {
            text.push_str(&line);
        }
    }
    blocks

}

#[derive(Debug, Serialize)]
struct CsvBlock {
    #[serde(rename = "No")]
    no: usize,
    #[serde(rename = "Text")]
    text: String,
    #[serde(rename = "Translated")]
    translated: String,
    #[serde(rename = "Start")]
    start: String,
    #[serde(rename = "End")]
    end: String,
}

// HTML タグを削除する関数
fn remove_html_tag(text: &str) -> String {
    let mut result = String::new();
    let mut is_tag = false;
    for c in text.chars() {
        if c == '<' {
            is_tag = true;
        } else if c == '>' {
            is_tag = false;
        } else if !is_tag {
            result.push(c);
        }
    }
    result
}

// 00:00:04,003 --> 00:00:06,965 の形式の文字列を分割して ("00:00:04,003", "00:00:06,965") の形式に変換する関数
fn parse_time_range(time_range: &str) -> (String, String) {
    let v: Vec<&str> = time_range.split(" --> ").collect();
    (v[0].to_string(), v[1].to_string())
}

// 各行を No, Start, End, Text に変換する関数
fn parse_line(no: usize, time_range: &str, text: &str) -> (usize, String, String, String) {
    let (start, end) = parse_time_range(time_range);
    let cleaned_text = remove_html_tag(text);
    (no, start, end, cleaned_text)
}

fn convert_file_block_to_csv_block(file_block: FileBlock) -> CsvBlock {
    let (no, start, end, text) = parse_line(file_block.no, &file_block.time_range, &file_block.text);
    CsvBlock {
        no: no,
        text: text,
        translated: "".to_string(),
        start: start,
        end: end,
    }
}

// CSV に書き込む関数
fn write_to_csv(data: Vec<FileBlock>, output_file: &str) {
    let file = File::create(output_file).expect("could not create file");
    let mut writer = Writer::from_writer(file);

    for block in data {
        let csv_block = convert_file_block_to_csv_block(block);
        writer.serialize(csv_block).expect("could not write to csv");
    }

    writer.flush().expect("failed to flush csv writer");
}

fn main() {
    let args = Args::parse();

    let input_path = args.input;
    let output_path = args.output.unwrap_or_else(|| {
        // 入力が hoge.en.srt なら hoge.en.csv に変換
        if input_path.ends_with(".srt") {
            input_path.trim_end_matches(".srt").to_string() + ".csv"
        } else {
            input_path.clone() + ".csv"
        }
    });

    let data = parse_file(&input_path);
    write_to_csv(data, &output_path);

    println!("✅ CSV出力完了: {}", output_path);
}
