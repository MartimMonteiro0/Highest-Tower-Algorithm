//em cima de um dado bloco, as duas dimensoes, da respetivs base
// tem que ser menores que a base do bloco que os suporta
// cada bloco é paralelopipedo, pode ser reorientado em qualquer direçao
// em incrementos de 90
// objetivo erguer a torre com maior altura


use std::io::{self, BufRead};


struct Bloco{
    l: u32,
    c: u32,
    a: u32,
}

struct tree{
    
}
/*
 *
 * a parte mais importante é a ordenaçao, como organizar a ordenaçao
 * prendiamos por comprimento, entao ordenavamos primariamente por C
 * mas aqui um detalhe interessante se tivermos a propriedade que l <= C
 * assim tambem ordenavamos pela largura entao os blocos com maior C,
 * vao suportar com C menor, caso tivermos C ==, ordenavamos a l descendentemente
 *
 */


/*
 * 
 * ordena como foi dito inicialmente c crescente, caso for igual ordena por l decrecente
 * porque? assim fica com a maior base para caber mais, caso tambem for igual, e como se vai buscar
 * por largura, entao e como esta organizado por comprimentos, so queremos va buscar o que pode 
 * garantir a restriçao que lj < li, j < i
 * ordena se decrescente pela a, algo trivial
 */
fn sort_blocks_by_dimensions(blocos: &mut [Bloco]){
    blocos.sort_unstable_by(|b1, b2| {
        b1.c.cmp(&b2.c)                    
            .then_with(|| b2.l.cmp(&b1.l)) 
            .then_with(|| b2.a.cmp(&b1.a)) 
    });
}

fn receive_input() -> Vec<Bloco>{
        let stdin = io::stdin();
        //RAII do rust, basicamente da lock do mutex da thread, para podermos mexer com segurança no stdin
        let mut reader = stdin.lock();

        let mut line = String::new();

        // a primeira linha contem sempre n
        reader.read_line(&mut line).unwrap();
        let n: usize = line.trim().parse().unwrap();

        let mut dimensao_blocos : Vec<Bloco> = Vec::with_capacity(3 * n);

        
        for _ in 0..n {
            // reaproveira ja a primeira string criada, evitando mais alocaçoes de memoria
            line.clear();
            reader.read_line(&mut line).unwrap();

            // cria um iterador nums, que guarda os valores da linha lida
            let mut nums = line.split_whitespace().flat_map(str::parse::<u32>);

            //da push. o next() devolve o atual em enum option(como é garantido input correto usa se unwrap:), avançando na iteraçao,
            let mut b =[
                nums.next().unwrap(),
                nums.next().unwrap(),
                nums.next().unwrap(),
            ];

            b.sort_unstable();

            //aqui faz se as trocas, para as tres rotaçoes possiveis
            // matendo l <= c

            let [x, y, z] = b;
            dimensao_blocos.push(Bloco { l: x, c: y, a: z });
            if y!=z{
                dimensao_blocos.push(Bloco { l: x, c: z, a: y });    
            }
            if x != y{
                dimensao_blocos.push(Bloco { l: y, c: z, a: x });
            }

            
        }

        sort_blocks_by_dimensions(&mut dimensao_blocos);

        // como o array de Bloco esta sorted, remove os duplicados, como a altura esta por ordem decrescente
        // fica sempre o de maior altura
        dimensao_blocos.dedup_by(|b1, b2| b1.l == b2.l && b1.c == b2.c);
        

    dimensao_blocos
}


fn main(){
    let mut input = receive_input();
    
}
