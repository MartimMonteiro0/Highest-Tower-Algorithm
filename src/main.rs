use std::io::{self, Read};

//em cima de um dado bloco, as duas dimensoes, da respetivs base
// tem que ser menores que a base do bloco que os suporta
// cada bloco é paralelopipedo, pode ser reorientado em qualquer direçao
// em incrementos de 90
// objetivo erguer a torre com maior altura

//input 
// uma linha contendo um inteiro positivo n, que corresponde ao numero de tipos
// de blocos diferentes que os fornecedores cpnseguem fabricar
// 
// n linhas, em que cada linha contém 3 inteiros separados por um unico espaço. que correspondem
// às dimensoes(largura, comprimento e altura) de cada um dos tipos de blocos
// 
// n é usize

fn receive_input() -> Vec<[u32;3]>{
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    //cria um iterador, com os numeros todos
    let mut nums = input.split_whitespace().flat_map(str::parse::<u32>);

    //retorna o primeiro valor, avança para o proximo, que ja sao dimensoes
    // next() devolve enum option, que o unwrap vai buscar o valor
    // como no enunciado o input esta sempre bem, nao se preocupa com panics
    let n = nums.next().unwrap() as usize;
    
    let mut dimensao_blocos: Vec< [u32; 3] > = Vec::with_capacity(n);

    // adiciona os diversos tipos de blocos, em 3 em 3
    for _ in 0..n{
        dimensao_blocos.push([nums.next().unwrap(), nums.next().unwrap(), nums.next().unwrap()]);
    }

    dimensao_blocos
}

fn main(){
    let dimensao_blocos = receive_input();
    
}
