// amane0:mode=cursor
fn main(){
    println!("Neovim内で、保存すると自動でGitHubにpushまでしてくれます。");
    println!();
    println!("なぜ必要か？ -> AtCoderでAI製ライブラリを使う際にURLを明記することになっています");
    println!("ちょうど私は関数を保存したりロードできたりするシステムをNeovimで作りたかったので");
    println!("セーブすると自動でpushしてGitHub上に保存し、ロードすると自動でURLを明記してくれるシステムを作りました");
    println!();
    println!("GitHubどころかGitコマンドを一切触らずに、keymapだけで自動でURLを生成してくれるので、集中できますね＋＋＋");
    println!("以下のように、URLが自動でするので、コンテスト中にURLを貼り忘れること自体がなくなります")
}


// https://github.com/AmanoNagare/test1231/blob/330a0a9e2706b2906887e951c306c46aa9ee0b69/rust/rust/sample.rs
use proconio::input;
fn add_a_b_test(){
    input!{a:usize,b:usize}
    println!("test, a + b = {}",a+b);
}
