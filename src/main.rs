//em cima de um dado bloco, as duas dimensoes, da respetivs base
// tem que ser menores que a base do bloco que os suporta
// cada bloco é paralelopipedo, pode ser reorientado em qualquer direçao
// em incrementos de 90
// objetivo erguer a torre com maior altura

const NONE :u32 = u32::MAX;

use std::io::{self, BufRead};


struct Bloco{
    l: u32,
    c: u32,
    a: u32,
}

// escolha de Fenwick tree, este vai ser o nosso DP
// guarda entao a DP, e o indice do bloco usado do vetor dos blocos
struct Fenw{
    t : Vec<( u32, u32)>
}

impl Fenw {

    #[inline]
    fn new( n : usize) -> Self{
        Self{
            t: vec![(0,NONE); n + 1],
        }
    }
    #[inline]
    fn update( &mut self, mut idx: usize, val: (u32, u32) ){
        while idx < self.t.len() {
            if self.t[idx].0 < val.0{
                self.t[idx] = val;
            }
            idx += idx & idx.wrapping_neg();
        }

    }

    #[inline]
    fn querry( &self, mut idx: usize ) -> ( u32, u32){
        let mut higher = ( 0, NONE);

        while idx > 0 {
            // em rust os tuplos indexam assim...
            if self.t[idx].0 > higher.0{
                higher = self.t[idx];
            }

            // 1 0 1 1 // 1 0 1 0 0
            // se eu quisesse retirar aquele um?
            // entao tira 1 e depois fazia and bitwase
            //  exemplo para o primeiro 1 0 1 1 &  1 0 1 0 = 1 0 1 0, para o segundo, 1 0 1 0 0 - 1 0 0 1 1= 1 0 0 0
            idx = idx & (idx - 1);
        }

        higher
    }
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
            if y != z{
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
#[inline]
fn print_out ( h_max: u32,base_idx: u32, vetor_bases: &[u32], block: &[Bloco]){
        let mut caminho = Vec::new();
        let mut curr = base_idx;
        while curr != NONE {
            caminho.push(curr as usize);
            curr = vetor_bases[curr as usize]; // vai de base para o topo
        }

        // e so uma das maneiras de dar print otimizado
        use std::io::Write;
        let stdout = io::stdout();
        let mut out = io::BufWriter::new(stdout.lock());

        //altura máxima h e número de blocos m
        writeln!(out, "{} {}", h_max, caminho.len()).unwrap();

        // m blocos a serem printados
        for idx in caminho {
            let b = &block[idx];
            writeln!(out, "{} {} {}", b.l, b.c, b.a).unwrap();
        }
}

#[inline]
fn algo( block: &[Bloco]){
    /*
     * nos queremos garantir a restriçao que Lj < L i, j < i, como tal
     * temos ja os comprimentos ordenados, tambem precisamos das larguras
     * que vao servir para indexar
     */
    let mut larguras: Vec<u32> = block.iter().map(|b| b.l).collect();
    larguras.sort_unstable();
    larguras.dedup();

    let mut tree = Fenw::new( block.len());

    // aqui neste vetor, vamos inicializar e por os blocos que ficam um em cima do
    // outro, quando esta NONE, significa que nao tem nada por cima
    let mut vetor_bases = vec![NONE; block.len()];

    for i in  0..block.len(){

        //indice de onde esta a largura
        let idx_l = larguras.binary_search(&block[i].l).unwrap() + 1;

        //vai buscar a melhor torre com uma largura estritamente menor que idx_l
        let ( best_height, best_j) = tree.querry(idx_l - 1);

        // a formula de dp[i] = A_i + max(dp_j);
        let dp_i = block[i].a + best_height;

        vetor_bases[i] = best_j;

        tree.uptade(idx_l, ( dp_i, i as u32));
    }

    //isto vai perguntar pela maior torre
    let (h_max, base_idx) = tree.querry(larguras.len());

    print_out(h_max, base_idx, &vetor_bases, block);
}

fn main(){
    /* receber input e ordenar primariamente  por C*/
    let input = receive_input();

    /* resolver realmente o problema */
    algo(&input);

}
