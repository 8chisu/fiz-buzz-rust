use std::u16;

/*
BSD 2-Clause License

Copyright (c) 2025, Daichi Hachisu

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

*/

// 一度配列にしてからiteratorを回して操作していくのは効率悪い？
fn array(start: u16, end: u16) -> Vec<u16> {
    // イテレーターでベクターに変換
    (start..=end).collect::<Vec<u16>>()
}

fn logic_fizz_buzz(n:u16) {
    match (n % 3, n % 5) {
        (0, _) => println!("Fizz"),
        (_, 0) => println!("Buzz"),
        (_, _) => println!("{}", n)
    }
}

fn main() {
    // 文字列を初期化し、追加する
    // ある数字を３で割った余りを求める。
    // ある数字を５で割った余りを求める。
    // ある数字が３で割り切れる場合は"Fizz"を文字列に追加
    // ある数字が５で割り切れる場合は"Buzz"を文字列に追加
    // ある数字が３または５で割り切れる場合には”FizzBuzz”を文字列に追加
    // 上記以外は数字を文字スライスに変換して文字列に追加
    // ある数字を文字列に変換
    // println!()マクロを使って文字列を出力
    //array(1, 15832).iter().for_each(|r| logic_fizz_buzz(*r));
}
#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn _1から5までの配列を返す() {
        assert_eq!(array(1, 5), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn _array関数の引数は0以上2e16以下() {
        // assert_eq!(array(-1, 5), (-1..5).collect()); は引数の値が
        // マイナスであり、オーバーフローしてしまうのでコンパイルエラー
        assert_eq!(
            array(u16::MIN, u16::MAX),
            (u16::MIN..=u16::MAX).collect::<Vec<u16>>()
        );
    }
    #[test]
    fn _fizzbuzzを出力() {
        array(1, 100).iter().for_each(|r| logic_fizz_buzz(*r));
    }
}
