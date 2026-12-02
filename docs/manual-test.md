# Roteiro de teste manual

Rodar no Firefox Developer Edition (ou outro Firefox ≥ 140) com
`pnpm -C extension exec web-ext run -s dist --firefox=/opt/firefox-developer/firefox`
(ou instalando `artifacts/*.zip` em `about:debugging` → "Carregar extensão temporária").

Marque cada item:

- [ ] Com 3 janelas abertas, instalar → abrir o painel pelo botão (ou `Ctrl+Alt+W`) → aviso de primeira execução → "Importar as outras janelas" → 4 workspaces, tudo numa janela.
- [ ] Trocar pelo painel (fecha sozinho), por `Ctrl+Alt+1…4` e por `Ctrl+Alt+PageDown/PageUp`; o botão da barra muda de cor/inicial e a dica mostra "Workspaces: <nome> (Ctrl+Alt+W)".
- [ ] Com um tema próprio instalado, nada no tema muda ao trocar de workspace.
- [ ] Remapear o atalho em `about:addons` → rodapé do painel acompanha.
- [ ] Preencher um formulário no workspace A, ir para B e voltar → texto e rolagem preservados.
- [ ] Fechar e abrir o Firefox → workspaces, cores, abas e workspace ativo voltam; um workspace vazio continua na lista.
- [ ] Fechar a última aba de um workspace → continua nele, com uma aba nova.
- [ ] Aba fixada aparece em todos os workspaces.
- [ ] Menu de contexto da aba → "Mover para workspace" → a aba some e aparece no destino.
- [ ] Arrastar uma aba do painel sobre outro workspace → move; arrastar um workspace → reordena.
- [ ] Arrastar uma aba para fora da janela → a nova janela fica no workspace da aba.
- [ ] Criar, editar (nome, ícone, cor da paleta) e excluir workspace pelas sub-telas com "‹"; excluir o único workspace fica bloqueado.
- [ ] Configurar descarte em 5 min, esperar → abas escondidas aparecem esmaecidas no painel (descarregadas) e recarregam ao voltar.
- [ ] Recarregar a extensão em `about:debugging` → nenhuma aba muda de workspace.
- [ ] Tema claro e escuro do sistema → painel acompanha.
- [ ] Botão posicionado ao lado do "voltar" via Personalizar barra de ferramentas.
- [ ] Abas dentro de um grupo de abas nativo do Firefox: trocar de workspace e voltar; anotar no README qualquer limitação observada.
