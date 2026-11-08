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


/*
 * 1 << 0 nao cabe
 * 1 << 1 cabe
 * 1 << 2 primeiro do max
 * 1 << 3 segundo do max
 * 1 << 4 primeiro do min
 * 1 << 5 segundo do min
 */
fn checks_if_fits_base( base_max: &[ u32; 3], base_min: &[ u32; 3]) -> u8{

    // ambos tem o mesmo tamanho

        let lar_max = base_max[0];
        let comp_max = base_max[1];

        let lar_min = base_min[0];
        let comp_min = base_min[1];

        if lar_min < lar_max && comp_min < comp_max {
            return 1 << 1 | 1 << 2 | 1 << 4;
        }
        else if lar_min < comp_max && comp_min < lar_max {
            return 1 << 1 | 1 << 3 | 1 << 4;
        }
        else if comp_min < lar_max && lar_min < comp_max {
            return 1 << 1 | 1 << 2 | 1 << 5;
        }

        1 << 0

}

fn try_fit (base_max: [ u32; 3], base_min: [ u32; 3], output :&mut Vec<[ u32; 3]>) -> bool{
    let flag = checks_if_fits_base(&base_max, &base_min);

    let base1 :[u32; 3];
    let base2 :[u32; 3];


    if (flag & 1 << 0) == 1 << 0{
        return false;
    }
    if ( flag & 1 << 2)== 1 << 2{
        base1 = base_max;
    }
    else if ( flag & 1 << 3) == 1 << 3{
        base1 = base_max;
    }else {
        base1 = [0,0,0];
    }

    if ( flag & 1 << 4) == 1 << 4 {
        base2 = base_min;
    }
    else if ( flag & 1 << 5) == 1 << 5 {
        base2 = base_min;
    }
    else {
        base2 = [0,0,0];
    }

    output.push(base1);
    output.push(base2);
    true
}



fn modificar_base(bloco: &[u32 ; 3], op : u8) -> [u32 ; 3]{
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
        base_block = [0,0,0];
    }
    

    let largura1 = base_block[0];
    let comprimento1 = base_block[1];
    let altura1 = base_block[2];

    return [largura1, comprimento1, altura1];
    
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
/*
 * fn algo(dimensao_blocos: &Vec< [u32 ; 3] >, output_bloc :&mut Vec<[ u32; 3]>){
    
    let tipo_base_max = modificar_base(&dimensao_blocos[0], MAX);
    let tipo_base_min = modificar_base(&dimensao_blocos[0], MIN);

    let fit = try_fit(tipo_base_max , tipo_base_min, output_bloc);

    if fit == false{
        return;
    }
}
*/

//ter em conta duplicados
fn algo(dimensao_blocos: &Vec< [u32 ; 3] >, output_bloc :&mut Vec<[ u32; 3]>){

    let mut vetor_blocos: Vec< [[u32 ; 3] ; 2]> = Vec::new();
    
    for i in 0..dimensao_blocos.len(){
    
        let tipo_base_max = modificar_base(&dimensao_blocos[i], MAX);
        let tipo_base_min = modificar_base(&dimensao_blocos[i], MIN);

        let bloco_base :[ [u32 ; 3]; 2] = [tipo_base_max, tipo_base_min] ; 
        vetor_blocos.push( bloco_base);
        
    }


    for i in 0..dimensao_blocos.len(){

        try_fit( vetor_blocos[i], vetor_blocos[i]);
        
    }

}
fn main(){
    let dimensao_blocos = receive_input();


    //escolhiamos por exemplo o primweiro tipo e a sua altura

    let mut output_bloc: Vec< [u32 ; 3] > = Vec::new();
    let max_altura : u32;

    //bem vou tentar só para tipo de um bloco, depois vou tentar generalizar...
    // bem a questao é no incio devo tentar maximizar altura ou nao? existe exemplos que fazem
    // isso, mas acho que nao e esse o caminho
    // e se tentarsemos maximizar a base, para tentar caber mais, vamos só com um tipo agora


    // fazer uma funçao que calculava a base min e base max de i bloco,
    // depois como tentavamos ordenar decrescente pelas dimensoes do bloco
    // a questao é que temos verificar ao mesmo tempo, se cabe na base e se tem altura maxima possivel
    // começamos no merge
    // merge( &mut output_bloc)
    // calculate_all_bases(&dimensao_blocos);
    // sort_bases( Vec < Vec < [u32; 3]>>) -> Vec < [u32; 3]>;
    // fits();
    // maximize_height( Vec < [u32; 3]> ) -> Vec < [u32; 3]>;

    
    algo(&dimensao_blocos, &mut output_bloc);



    max_altura = calcular_altura(&output_bloc);
    print_output(output_bloc,max_altura);
}

#[cfg(test)]
mod test{
    use super::*;
    #[test]
    fn try_1_type(){
        let type1 = [5, 10 , 20];
        let type2 = [ 20, 3, 2];
        let type3 = [ 8, 9, 10];
        let type4 = [ 20, 10, 5];

        let ouptut1 : Vec<[u32;3] > = Vec::new();
        let ouptut2 : Vec<[u32;3] > = Vec::new();
        let ouptut3 : Vec<[u32;3] > = Vec::new();
        let ouptut4 : Vec<[u32;3]  > = Vec::new(); 

        //depois dentro destes asserts, vai ter um funçao que faça o algoritmo completo

        /*
         * assert_eq!();
         *assert_eq!();
         *assert_eq!();
        assert_eq!();
        */
    }

    #[test]
    fn try_2_or_more_types(){
        /* bla bla */
    }
}
