//
//  ReadingCardsView.swift
//  weimo
//
//  Created by 文均 on 2026/3/28.
//

import SwiftUI

struct ReadingCardsView: View {
    private let readingCards: [(text: String, timestamp: Date)] = [
        (
            text: "学古汉语须一个字一个字地学，每个字都是一个小宇宙。汉字里有种原始的神性，把渺小的人心与无穷的自然（或曰天、道）相连通。当所有的注意力沉浸在一个字里，就通了自然，通了天地，通了神。而汉字简化的过程，就是汉字去神性的过程，当然也是去艺术性的过程。清朝训诂学的发展与篆隶书法的复兴，或许隐隐有通过恢复汉字的神性与艺术性，来凸显汉人主体意识的意思。看何绍基或吴昌硕的字，是一个字一个字地写，每个字自成一个小宇宙，一个笔画气象万千。",
            timestamp: Calendar.current.date(
                from: DateComponents(year: 2026, month: 3, day: 27, hour: 20, minute: 15)
            ) ?? .now
        ),
        (
            text: "武侠是失败者的艺术，江湖是失败者的栖居所。这是为什么香港和台湾会产生武侠小说和武侠电影的原因。",
            timestamp: Calendar.current.date(
                from: DateComponents(year: 2026, month: 3, day: 28, hour: 9, minute: 30)
            ) ?? .now
        )
    ]

    var body: some View {
        ScrollView {
            GlassEffectContainer(spacing: 20) {
                VStack(spacing: 20) {
                    ForEach(readingCards.indices, id: \.self) { index in
                        ReadingCardView(
                            text: readingCards[index].text,
                            timestamp: readingCards[index].timestamp
                        )
                    }
                }
            }
            .frame(maxWidth: 760)
            .frame(maxWidth: .infinity)
            .padding(.horizontal, 28)
            .padding(.vertical, 36)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }
}

#Preview {
    ReadingCardsView()
}
