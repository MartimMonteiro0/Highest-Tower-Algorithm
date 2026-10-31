use std::io::{self, BufRead};

//em cima de um dado bloco, as duas dimensoes, da respetivs base
// tem que ser menores que a base do bloco que os suporta
// cada bloco é paralelopipedo, pode ser reorientado em qualquer direçao
// em incrementos de 90
// objetivo erguer a torre com maior altura


const MIN: u8 = 1 << 0;
const MAX: u8 = 1 << 1;
fn calcular_altura( blocos: &Vec<[u32 ; 3]>) -> u32{

    let mut  height = 0;
    for i in 0..blocos.len(){
        height+=blocos[i][2];
    }
    height
}

fn maximzar_base( bloco: &[u32 ; 3] ) -> [u32 ; 3]{

    let mut max_base : [u32 ; 3] = [0 ; 3];
    
    let mut largura1 = bloco[0];
    let mut comprimento1 = bloco[1];
    let mut altura1 = bloco[2];

    loop {
        let mut temp;
        if altura1 > comprimento1{
            temp = comprimento1;
            comprimento1 = altura1;
            altura1 = temp;
        }

        if altura1 > largura1{
            temp = largura1;
            largura1 = altura1;
            altura1 = temp;
        }

        if comprimento1 >= altura1 && largura1 >= altura1{
            break;
        }
    }

    max_base[0] = largura1;
    max_base[1] = comprimento1;
    max_base[2] = altura1;
    
    max_base
}

fn checks_if_fits_base(){
    
}
fn modificar_base(bloco: &[u32 ; 3], op : u8) -> Vec<[u32 ; 3]>{
    //nestes ifs descobrimos as bases, depois deles criamos duas bases diferentes
    let base_block: [u32 ; 3]; 
    if (op & MIN) == MIN{
        //minimizar, basicamente tornar a base com dimensoes mais pequenas
        base_block = maximizar_altura(bloco);
    }
    else if (op & MAX) == MAX {
        base_block = maximzar_base(bloco);
    }
    else {
        //caso nao de certo, nao sei porque lol
        return vec![];
    }

    
    let mut possible_bases: Vec<[u32 ; 3]> = Vec::new();
    
    let largura1 = base_block[0];
    let comprimento1 = base_block[1];
    let altura1 = base_block[2];

    possible_bases.push([largura1, comprimento1, altura1]);
    possible_bases.push([comprimento1, largura1, altura1]);


    possible_bases
}


fn maximizar_altura(bloco: &[u32 ; 3]) -> [u32 ; 3]{
    let mut max_altura : u32;
    let mut largura1 = bloco[0];
    let mut comprimento1 = bloco[1];
    let mut altura1 = bloco[2];

    max_altura = altura1;
    loop{
        let mut temp;
        if largura1 > max_altura{
            temp = max_altura;
            max_altura = largura1;
            altura1 = max_altura;
            largura1 = temp;

        }
        if comprimento1 > max_altura {
            temp = max_altura;
            max_altura = comprimento1;
            altura1 = max_altura;
            comprimento1 = temp;
        }

        if altura1 == max_altura{
            break;
        }
    }
    [largura1, comprimento1, altura1]
}
//input
// uma linha contendo um inteiro positivo n, que corresponde ao numero de tipos
// de blocos diferentes que os fornecedores cpnseguem fabricar
//
// n linhas, em que cada linha contém 3 inteiros separados por um unico espaço. que correspondem
// às dimensoes(largura, comprimento e altura) de cada um dos tipos de blocos
//
// n é usize

fn receive_input() -> Vec<[u32;3]>{
        let stdin = io::stdin();
        //RAII do rust, basicamente da lock do mutex da thread, para podermos mexer com segurança no stdin
        let mut reader = stdin.lock();

        let mut line = String::new();

        // a primeira linha contem sempre n
        reader.read_line(&mut line).unwrap();
        let n: usize = line.trim().parse().unwrap();

        let mut dimensao_blocos = Vec::with_capacity(n);


        for _ in 0..n {
            // reaproveira ja a primeira string criada, evitando mais alocaçoes de memoria
            line.clear();
            reader.read_line(&mut line).unwrap();

            // cria um iterador nums, que guarda os valores da linha lida
            let mut nums = line.split_whitespace().flat_map(str::parse::<u32>);

            //da push. o next() devolve o atual em enum option(como é garantido input correto usa se unwrap:), avançando na iteraçao,
            dimensao_blocos.push([
                nums.next().unwrap(),
                nums.next().unwrap(),
                nums.next().unwrap(),
            ]);
        }

    dimensao_blocos
}

//output:
//
// uma linha contendo a altura maxima da torre h, e o segundo o numero de blocos utilizados para constrir a torre,m
//
// m linhas:
// contem 3 inteiros separados por n linhas com as dimensoes (largura, comprimento e altura), de cada
// bloco utilizado para construir a torre, desde a base até ao topo
//
//

fn print_output ( blocos_utilizados: Vec<[u32; 3]>, max: u32){

    println!("{} {}", max, blocos_utilizados.len());
    for v in &blocos_utilizados{
        for i in v{
            print!("{} ",i);
        }
        print!("\n");
    }

}
fn main(){
    let dimensao_blocos = receive_input();


    //escolhiamos por exemplo o primweiro tipo e a sua altura

    let mut output_bloc: Vec< [u32 ; 3] > = Vec::new();
    let mut max_altura : u32;

    //bem vou tentar só para tipo de um bloco, depois vou tentar generalizar...
    // bem a questao é no incio devo tentar maximizar altura ou nao? existe exemplos que fazem
    // isso, mas acho que nao e esse o caminho
    // e se tentarsemos maximizar a base, para tentar caber mais, vamos só com um tipo agora


    //maximizar altura
    maximizar_altura(&dimensao_blocos[0]);

    //maximizar base ou minimizar base
    modificar_base(&dimensao_blocos[0], 1);

    checks_if_fits_base();


    max_altura = calcular_altura(&output_bloc);
    print_output(output_bloc,max_altura);
}
