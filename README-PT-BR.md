# Macronaut PT-BR — tradução comunitária

Esta é uma adaptação comunitária do **Macronaut 2.5.5** com tradução da interface para português brasileiro.

## O que foi traduzido

- Ações da paleta e nomes de etapas: Clique, Digitar, Aguardar, Detectar, Se / Senão, Repetir, Definir variável, Ir para, Fim e Comentário.
- Barra de ações, barra inferior, autoclicker e registro de execução.
- Biblioteca de scripts e operações de importação/exportação.
- Boa parte dos painéis de configurações, atalhos, segurança, mouse, digitação, aparência, atualizações, privacidade e estatísticas.
- Editores de etapas, mensagens e dicas mais comuns.
- Painel de ajuda reescrito em português brasileiro.

## Estado desta versão

**Tradução beta de código-fonte.** A interface principal e os fluxos mais usados foram traduzidos, mas ainda podem existir textos em inglês em mensagens menos frequentes, relatórios técnicos, descrições internas e telas específicas. Alguns termos técnicos e nomes de formatos foram mantidos intencionalmente.

O projeto original não possuía uma camada de localização pronta. Por isso, esta edição traduz textos diretamente no código da interface. A lógica de execução, o formato JSON dos scripts, os atalhos internos e os identificadores de ações foram preservados sempre que possível.

## Compilar no Windows

É necessário instalar Rust (toolchain MSVC) e os componentes de compilação do Visual Studio.

1. Extraia o ZIP em uma pasta.
2. Abra o PowerShell nessa pasta.
3. Execute:

```powershell
cd crates
cargo build --release -p macronaut
```

O executável será gerado em:

```text
crates\target\release\Macronaut.exe
```

O Macronaut é distribuído originalmente como executável sem instalador. Esta compilação mantém esse modelo; scripts e configurações continuam sendo armazenados conforme o comportamento do aplicativo original.


## Compilar gratuitamente na nuvem (sem instalar Rust no computador)

O repositório inclui um fluxo do **GitHub Actions** em `.github/workflows/compilar-windows.yml`.
Ele usa um ambiente Windows fornecido pelo GitHub, instala a toolchain Rust estável nesse ambiente
remoto e compila o aplicativo para Windows x64.

### Como obter o executável

1. Envie todo o conteúdo desta pasta para um repositório GitHub seu (a pasta `crates` deve ficar na raiz do repositório).
2. No GitHub, abra a aba **Actions** e selecione **Compilar Macronaut PT-BR para Windows**.
3. Clique em **Run workflow** e confirme em **Run workflow** novamente. Também haverá compilação automática quando houver alterações em `crates/` na branch `main` ou `master`.
4. Aguarde a execução ficar verde e abra a execução concluída.
5. Na seção **Artifacts**, baixe `Macronaut-PTBR-Windows-x64` e extraia o ZIP. O arquivo principal será `Macronaut-PTBR.exe`.

Não é necessário instalar Rust, Cargo ou Visual Studio no computador local. A compilação ocorre nos servidores do GitHub.

**Observação:** o primeiro build pode demorar alguns minutos. O artefato fica disponível por 14 dias. Se a compilação falhar, abra a execução e consulte os registros do passo que apresentou erro.

## Créditos e licença

- Projeto original: https://github.com/gtjevptje/Macronaut
- Licença: GNU GPL-3.0-or-later
- Esta tradução é uma adaptação comunitária não oficial e não é endossada pelo mantenedor original.

Consulte `LICENSE` para os termos completos.
