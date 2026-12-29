<!-- made_from 5a3748 top -->
# O que é protegido e o que não é

*Conferido com o código do app e com as configurações de united-humanity.us em 9 de dezembro de 2026; o que é retirado das fotos e dos vídeos, de novo em 23 de dezembro de 2026. A versão longa é [Como a sua privacidade é construída](/library#how-your-privacy-is-built).*

Esta página é para quem está começando no HumanityOS. Ela diz, em palavras simples, o que o app mantém privado, o que ele não mantém e o que ninguém consegue proteger para você. Onde a verdade incomoda, ela diz.

<!-- made_from 6b642a What is kept private -->
## O que é mantido privado

- **Suas mensagens diretas e conversas em grupo são criptografadas.** Seu celular (telemóvel) ou computador tranca cada mensagem antes de ela sair, e só as pessoas a quem ela se destina conseguem abrir. O servidor que transporta a mensagem não consegue ler.
- **O servidor não anota quem enviou uma mensagem direta.** Ele guarda duas cópias criptografadas: uma na caixa de correio da pessoa a quem a mensagem se destina e uma na sua, para que seus outros aparelhos possam mostrar o que você enviou. Nenhuma das duas cópias diz quem enviou. Ele guarda as cópias por 30 dias, a não ser que esse servidor defina outro prazo, lidas ou não, e depois as exclui. Os backups (cópias de segurança) dele guardam cópias por mais tempo: em united-humanity.us, até cerca de 15 dias a mais, e um backup que um admin faz à mão fica até que dez mais novos tomem o lugar dele. Você pode esvaziar antes a sua própria caixa de correio no servidor (Excluir minha caixa de correio no servidor, no menu da engrenagem ao lado das suas mensagens diretas, um botão que você mantém pressionado por 5 segundos); a cópia na caixa de correio da outra pessoa fica até acabar o prazo.
- **Não há cadastro.** Nenhum endereço de e-mail, nenhum número de telefone e nenhuma senha ficam guardados em nenhum servidor. Sua conta é uma chave que fica no seu próprio aparelho.
- **Um celular bloqueado não conta o que dizem suas mensagens.** A notificação diz de quem é a mensagem, nunca o que ela diz (a não ser que você escolha isso). Se o seu celular está configurado para esconder conteúdo sensível na tela bloqueada, um celular bloqueado com PIN, padrão ou senha mostra só que chegou algo novo. Você pode desligar até isso em Configurações, Notificações, e então ele não mostra nada.
- **Quem você não conhece pede primeiro.** Alguém que não é uma das suas amizades não consegue enviar uma mensagem a você. Só pode pedir para entrar em contato, e você escolhe. Você pode mudar quem pode falar com você em Configurações, Segurança no app, ou com o botão Segurança embaixo do seu nome no chat do site.
- **A maioria das fotos e dos vídeos perde a informação de onde foi feita.** Antes que uma foto ou um vídeo saia do seu aparelho, o app retira os detalhes escondidos, como onde e quando foi feito e com que câmera. Ele faz isso com os tipos comuns de foto (JPEG, PNG, WebP, GIF, TIFF e DNG, e no app também HEIC e AVIF) e de vídeo (MP4, MOV, 3GP, WebM e MKV). Se não conseguir ler um deles, ele avisa você antes que qualquer coisa seja enviada. Isso não cobre tudo:
  - A foto bruta própria de uma câmera (NEF, CR2, ARW e outras) não pode ser limpa por completo: ela precisa de alguns desses detalhes para abrir. O app avisa você, e pergunta antes de enviar.
  - O site não consegue limpar uma foto HEIC ou AVIF no seu aparelho. Antes que uma delas vá para uma sala ou para a página Arquivos, ele pergunta a você: “Enviar mesmo assim, ou não enviar?” Se você enviar, o servidor retira os detalhes quando ela chega.
  - O que a própria foto ou o próprio vídeo mostra continua lá: uma placa de rua, o número de uma casa, um rosto.
  - Retirar os detalhes é uma opção, ligada no começo. Se você desligar, o app se lembra, e as fotos seguintes vão com os detalhes delas até você ligar de novo.

<!-- made_from baeb3e What is not private -->
## O que não é privado

- **As salas não são criptografadas.** As pessoas que operam um servidor podem ler todas as mensagens das salas dele. Uma sala aberta a Qualquer pessoa pode ser lida no site por gente que nunca entrou no servidor, e as mensagens novas dela são copiadas para os servidores vinculados a ele. Cada sala diz, acima da caixa onde você digita, quem pode ler. Um servidor exclui as mensagens das salas depois de um ano, a não ser que o titular dele tenha escolhido outro prazo; as mensagens fixadas, e tudo o que está em #announcements, ficam. A mesma linha acima da caixa diz por quanto tempo. Diga ali só o que você diria em um lugar público.
- **O servidor sabe quem você é e para a caixa de correio de quem você escreve.** Ele vê quem você é cada vez que você entra na conta, mas desde 8 de dezembro de 2026 o registro dele não anota sua chave nem seu nome (uma exceção: se o seu app do jogo fizer um movimento que ninguém conseguiria fazer, a linha traz a primeira parte da sua chave). Em united-humanity.us esse registro é guardado por 14 dias. De cada mensagem direta criptografada, ele guarda de quem é a caixa de correio a que ela se destina e o dia em que chegou. Ele vê quem enviou no momento do envio, mas não guarda isso. Um servidor que alguém modificou poderia guardar mais, por isso quem opera o seu servidor importa tanto quanto o app. A página de privacidade de cada servidor (em /privacy no site dele) diz quem opera o servidor, ou diz claramente que o titular ainda não informou.
- **Um grupo mostra quem está falando, em mais de um servidor.** O que se diz em uma conversa de grupo é criptografado, mas o servidor pode ver o nome do grupo, quem está nele e quem escreveu quando, e copia tudo isso, com as mensagens criptografadas, para todos os servidores vinculados a ele. As mensagens de um grupo não têm data para acabar: um servidor só as exclui quando a pessoa que as escreveu, ou a pessoa que criou o grupo, apaga a conta dela ali.
- **Um relato de erro é visto.** Qualquer pessoa pode ler o que um relato de erro diz. Quem enviou, e a página e o navegador de onde veio, só os admins e a equipe de moderação do servidor podem ver.

<!-- made_from f4d1b5 Your recovery phrase is your account -->
## Sua frase de recuperação é a sua conta

Suas 24 palavras são o caminho de volta para a sua conta. Escreva-as em um papel e guarde esse papel em um lugar seguro. Ninguém consegue restaurar essas palavras para você, nem mesmo as pessoas que fazem o HumanityOS.

- **Se você perder o celular e o papel, a conta se perde**, a não ser que você tenha escolhido pessoas de confiança para guardar partes da frase de recuperação (Configurações, Conta, Recuperação com pessoas de confiança).
- **Um celular perdido perde as mensagens antigas.** Suas 24 palavras em outro aparelho trazem de volta sua conta e as mensagens diretas que o servidor ainda guarda, 30 dias delas, a não ser que ele defina outro prazo. As mais antigas estavam guardadas só no celular perdido.
- **Excluir os dados do app exclui sua chave.** Desinstalar o app do celular faz isso, e apagar os dados de um navegador também faz, no caso do site. Suas 24 palavras trazem a chave de volta, ou as pessoas de confiança que você escolheu.
- **Suas 24 palavras também abrem suas mensagens criptografadas antigas.** Quem conseguir essas palavras, mesmo anos depois, consegue abrir todas as mensagens criptografadas para você que um servidor ou um backup ainda guarde. O app ainda não troca as chaves dele à medida que uma conversa avança, o que manteria fechadas as mensagens antigas; isso está planejado, não em uso. Mantenha o papel tão seguro quanto você mantém o celular.

<!-- made_from c6ee46 A shared phone is a shared account -->
## Um celular dividido é uma conta dividida

Quem consegue abrir o app no seu celular pode ler suas mensagens e escrever como se fosse você. Tranque sua chave com uma frase-senha ou um PIN, para que o app peça isso quando abrir. Um celular bloqueado só com um deslizar de dedo, sem PIN, padrão ou senha, mostra todas as notificações inteiras na tela bloqueada: é assim que o Android funciona.

<!-- made_from 12eaf6 What nobody can protect, and why -->
## O que ninguém consegue proteger, e por quê

- **A pessoa para quem você escreve.** Ela pode tirar uma foto da tela, copiar sua mensagem ou mostrá-la a outras pessoas. Toda mensagem leva a sua assinatura digital, por isso essa pessoa pode provar que foi você quem escreveu.
- **Seu próprio aparelho.** Quem estiver com ele desbloqueado na mão, ou um programa nocivo instalado nele, consegue ler o que você consegue ler.
- **Seu endereço de rede, do servidor que você usa.** Todo servidor vê o endereço de um aparelho conectado a ele: é assim que a internet funciona. O HumanityOS não o coloca no banco de dados dele, mas os registros guardam o endereço. Em united-humanity.us, o registro do servidor web guarda o endereço de cada visitante por cerca de três dias; um endereço que faz pedidos demais é guardado por cerca de cinco semanas pela proteção que o bloqueia; e o registro do próprio servidor, guardado por 14 dias, não anota nenhum endereço: quando recusa entradas por virem com frequência demais, ele anota um código curto que muda todos os dias e não pode ser transformado de volta no endereço.
- **O que um tribunal manda um servidor entregar.** *Isto é uma lei.* Cada servidor deve obedecer à lei do lugar onde está o computador dele. Um tribunal pode mandar que ele entregue o que guarda: as mensagens e os arquivos das salas dele, os nomes e as chaves dos membros, as denúncias e os banimentos, os nomes e os membros dos grupos e quem escreveu quando, os registros e os backups dele. Isso inclui toda mensagem criptografada que ainda esteja nas caixas de correio e nos grupos dele, lida ou não, e as cópias de quem enviou. O servidor não consegue abrir as criptografadas, por isso não consegue entregar o que elas dizem.
- **Notificações no site.** *Isto é uma regra da empresa dona da plataforma.* Enquanto o site não está aberto, os navegadores só entregam as notificações dele pelo serviço da própria empresa que faz o navegador (o do Google para o Chrome, o da Mozilla para o Firefox, o da Apple para o Safari). Essa empresa vê qual servidor enviou uma notificação, quando ela chega e que tamanho tem, nunca as palavras. Se você prefere que ela não veja isso, deixe desligadas as notificações do site, ou use o app.

<!-- made_from 6480dd Read more -->
## Leia mais

- [Como a sua privacidade é construída](/library#how-your-privacy-is-built): a versão longa, com as razões por trás de cada escolha.
- [Quem consegue ler suas mensagens](/library#who-can-read-your-messages): o HumanityOS ao lado de 13 outras plataformas.
- [Software inacabado](/library#unfinished-software): o que pode dar errado enquanto o app está sendo construído.
- [Sua privacidade em chamadas e salas de voz](https://github.com/Shaostoul/Humanity/blob/main/docs/user/privacy.md): quem pode ver seu endereço de rede em uma chamada.
