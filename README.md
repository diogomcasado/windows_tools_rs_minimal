# 🪟 Windows Activator GUI

App desktop em **Rust + egui** para ativar/desativar o Windows 10/11 via KMS público (`kms8.msguides.com`).

> ⚠️ **Aviso legal:** apenas para fins educacionais. Prefira sempre uma licença oficial da Microsoft.

---

## ✨ Funcionalidades

- ✅ **Ativar** — detecta a edição (`Home`, `Pro`, `Education`, `Enterprise`...) e aplica a chave correta
- 🗑 **Desativar** — remove a chave instalada (`/upk`, `/cpky`)
- ⚡ **Não trava a GUI** — operações rodam em thread separada
- 🎨 **Feedback visual** — spinner, botões desabilitados e progresso passo a passo
- 🪟 **Sem console** em builds release

---

## 🚀 Compilar e rodar

**Pré-requisitos:** Rust stable + Windows 10/11 + **Administrador**

```bash
cargo build --release

```
```bash
upx --best --lzma xxx\target\release\windows-activator-gui.exe

```



Made for educational purposes only.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
