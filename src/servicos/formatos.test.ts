import { describe, expect, it } from 'vitest'
import { dataRegistrada, formatarProcesso, mascaraCnpj, mascaraCpf, mascaraDocumento, mascaraTelefone, preencherMeses, tamanho } from './formatos'

describe('formatos', () => {
  it('aplica máscaras', () => {
    expect(mascaraCpf('52998224725')).toBe('529.982.247-25')
    expect(mascaraCpf('5299822')).toBe('529.982.2')
    expect(mascaraCpf('529982247')).toBe('529.982.247')
    expect(mascaraCnpj('11222333000181')).toBe('11.222.333/0001-81')
    expect(mascaraDocumento('529.982.247-25')).toBe('529.982.247-25')
    expect(mascaraDocumento('529.982.247-250')).toBe('52.998.224/7250')
    expect(mascaraCnpj('12abc34501de35')).toBe('12.ABC.345/01DE-35')
    expect(mascaraTelefone('91999990000')).toBe('(91) 99999-0000')
    expect(mascaraTelefone('9133330000')).toBe('(91) 3333-0000')
  })
  it('formata só números completos do CNJ', () => {
    expect(formatarProcesso('00000010020268140301')).toBe('0000001-00.2026.8.14.0301')
    expect(formatarProcesso('IPL 123/2026')).toBe('IPL 123/2026')
  })
  it('mantém o horário original da captura', () => {
    expect(dataRegistrada('2026-12-18T23:59:01.123+09:00')).toBe('18/12/2026 23:59:01')
  })
  it('mostra tamanhos e meses vazios', () => {
    expect(tamanho(1536)).toBe('1,5 KB')
    expect(tamanho(null)).toBe('indisponível')
    expect(preencherMeses([{ nome: '2026-11', total: 2 }, { nome: '2027-01', total: 1 }]).map((x) => x.total)).toEqual([2, 0, 1])
  })
})
