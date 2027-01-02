<!-- made_from ad27e9 top -->
# 一页读懂 HumanityOS

**一次读完整个项目：它是什么，为什么存在，有哪些部分、各部分怎样配合，以及目前进展到哪里。**写给想先看清全貌、再了解细节的任何人：新来的人、合作伙伴、评审者、贡献者，或者 AI。每一节的末尾都会指出，细节写在哪份文档里。2026 年 12 月 17 日对照代码仓库核对过（飞船的储备处和各种语言，是 2026 年 12 月 26 日核对的）；如果某个部分变化较大，使这里的某一行不再正确，请在同一次更改中改正这一行。

<!-- made_from 902f05 In one paragraph -->
## 一段话说清楚

HumanityOS 是一个免费应用，分成两半。一半是现实生活的日常工具：私密的聊天和通话、任务、日历、笔记、文件、市场、组织、投票，还有一座收藏实用知识的图书馆（种菜、干净的水、电力、急救、制作与维修）。另一半是一款 3D 游戏，故事发生在一艘聚居飞船上：你种出食物，照管水和电，修好坏掉的东西，让一个家一直运转下去。游戏遵循同样的规则，用的是真实世界的数字，所以你在游戏里练会的，在你真正生活的地方也管用。它无需注册，不在任何服务器上存放密码，没有广告，也没有所有者，而且全部开源。它可以在 Windows、Linux 和 macOS 上运行，有 Android 应用（测试中），也可以在任何网页浏览器里使用，网址是 https://united-humanity.us。

<!-- made_from 400caf Why it exists -->
## 它为什么存在

我们的使命是终结贫困、团结全人类，办法是给每个人（以及每个 AI）免费的工具，去满足自己的需要：水、能源、食物、住所、知识和发言权。它不是创业公司，也没有任何东西要卖。道理很实际：一个家庭如果能自己满足一部分需要，就没那么容易被涨价逼得过不下去；一条街上都是这样的家庭，大家就能一起熬过艰难的一个月，而不是一家接一家地垮掉。HumanityOS 免费教这些技能，并给人们工具，让大家围绕这些技能组织起来。

它始于 2019 年 1 月，当时叫 Project Universe，2026 年 1 月 1 日改名为 HumanityOS。

更多：[《HumanityOS 能帮上什么》](/library#how-humanityos-helps)（为什么值得做，分别从一个人、一个街区和一个国家来说）和[《人类的使命》](/library#humanitys-mission)（背后的思考）。

<!-- made_from 17f973 The idea that shapes everything: two realities -->
## 贯穿一切的理念：两种现实

每个领域都有两份：一份是现实生活的工具，一份是游戏里的系统。应用的页面始终是你的现实生活。游戏是你从**游戏**页面走进去的地方，走出来，就回到了你的生活。两者之间没有切换开关；你身在哪里，哪里就是界线。游戏是为了教学而存在的：它是可以放心练习的地方，用的是同一个作物模型、同样的水电计算方法和同样的技能，也就是图书馆教你用在真实的菜园、集雨桶和电费单上的那些。

更多：[two-realities.md](/library#two-realities)。

<!-- made_from 407acf Your real life: the app -->
## 你的现实生活：应用

大约 40 个页面，在桌面应用里，网站上也有对应的一份。

| 部分 | 你能得到什么 |
|---|---|
| 交流 | 服务器上的聊天频道、端到端加密的私信、语音和视频通话、语音频道、语音消息、通知 |
| 安排 | 任务、日历、笔记，以及你存放在自己电脑上和服务器上的文件 |
| 你的物品 | “财物”（你拥有什么、有多少、放在哪里，在你的设备上加密）和“市场”（带签名的真实物品信息；它为买家和卖家牵线，从不经手钱） |
| 社区 | 有成员、角色和签名变更记录的组织；服务器“投票”页面上的提案和签名投票；“法律”页面（你所在地的法律，一层辖区套着一层辖区） |
| 学习 | 图书馆（远不止 100 篇实用指南，涉及食物、水、住所、电力、急救、制作与维修，还有《人类公约》和项目自己的文档）、教程，以及一部词典，能解释每个页面上任何带标记的词 |
| 安全 | 拉黑（在游戏里也会隐藏被拉黑的人）、举报、选择谁能找到你、隐藏并留存 |
| 创作和观看 | 音乐、直播台（开始直播）、观看，以及应用（一个游戏库和 HumanityOS 自己的工具） |
| AI，想用才用 | 默认什么都不安装。每个 AI 模型都由你自己选择下载；凡是能用到 AI 模型的功能，没有它也照样能用 |

在电脑上，HumanityOS 以两个程序运行：一个是游戏，另一个是在后台运行的小助手，它的图标在时钟旁边。如果你选择这样做，小助手会在游戏关闭时让你保持连接，并送来通知；它的菜单可以开始玩游戏、打开“聊天”、锁定或解锁你的身份、暂时全部静音，或者退出。更多：[《时钟旁边的图标》](/library#the-icon-beside-the-clock)。

更多：[《HumanityOS 的每一个页面》](/library#every-page)，以及页面登记表 [PAGES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/PAGES.md)。

<!-- made_from 2aecbc The game: a home aboard a colony ship -->
## 游戏：聚居飞船上的家

**背景。**几百年以后，人类已是一家，一支母舰舰队在恒星之间航行：每艘母舰都是一座城市，靠旋转的圆筒舱，在边缘产生与地球上相同的重量。船上的每个家都是一处地球式的家园，有长在真实土壤里的真实作物，有真实的水、真实的电和真实的维修。你是船员，用自己喜欢的任何方式出力。更多：[《舰队》](/library#the-fleet)和[《这个游戏里哪些是虚构的》](/library#what-is-made-up-in-this-game)。

**你做什么。**大约 90 种活动，每一种都让你亲手满足一项需要：种地（所有作物都按同一个作物模型生长）、饲养动物、做饭、制作、建造、给家里布线和铺设管道、驾驶地面载具、照料自己的身体（用真实刻度的仪表显示生命体征）、训练 11 个门类的 90 项技能，以及教授真实步骤的生存引导任务。没有一项是必须做的：你可以改为从飞船的储备处拿你需要的东西，让它自动完成，和一群人分担，或者让它在后台运行。游戏里没有钱：什么都没有价格，用不着的东西，你就还回去。更多：[activities.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/activities.md)。

**世界。**一个真实的太阳系，每个天体都在它真实的位置上；地球按真实比例呈现，从轨道一直到地面，有实时天气和立体的云。原则是真实优先：采用 2030 年前后发布的游戏会用的技术来做，绝不用只是看起来像、以后还得扔掉的东西凑数。

**怎么玩。**可以一个人离线玩，存档在你的电脑上；也可以通过任何 HumanityOS 服务器和别人一起玩。每个深入的系统都遵循同一条规则：有两种模式，一种是完全写实，另一种是简化模式，普通游玩默认使用简化模式。用文本编辑器就能改造这个游戏：规则、数字和按键设置都在纯文本文件里，用记事本就能打开和更改。

**正在建设。**一个飞船生成器，根据一段简短的描述，就能造出各种大小的聚居飞船，它将取代今天由人手摆放的临时世界；还有一个最小的家，能放进飞船上的地块。更多：[ship-generator.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/ship-generator.md) 和 [mothership-master-plan.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mothership-master-plan.md)。

<!-- made_from 9de9d9 Your identity and privacy -->
## 你的身份与隐私

- **你的账号是一把在你自己设备上生成的密钥。**无需注册，也不在任何服务器上存放密码。24 个单词的恢复短语可以在任何设备上恢复它；你信任的人还可以每人保管恢复短语的一个分片，以防有一天连恢复短语也丢了。
- **后量子密码。**你的身份用 ML-DSA-65（FIPS 204）签名。私信用 ML-KEM-768（FIPS 203）和 AES-256-GCM 加密：服务器读不了私信，不记录私信是谁发的，并且默认在 30 天后删除私信，无论读没读过。你的消息记录加密保存在你的设备上。
- **私密的东西始终私密。**你的身体测量数据、个人资料里的私人笔记和财物清单，绝不会送到服务器。桌面应用把它们加密保存；网站把个人资料里的这些内容保存在你的浏览器里，目前还没有加密。你在“笔记”页面写的内容，只会以加密的形式离开你的设备：送到你自己的其他设备，或者写进你自己做的备份。
- **不跟踪。**没有分析统计，没有跟踪像素，服务器的数据库里也没有 IP 地址这一列。
- **密钥来自人，而不是服务器。**凡是加密后只让你打开的内容，用的都是你自己签过名的密钥卡上的密钥，绝不用服务器列表里的密钥。

更多：[《什么受保护，什么不受保护》](/library#what-is-protected)、[identity.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/identity.md)，以及列出每一种算法的 [cryptography.md](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/cryptography.md)。

<!-- made_from 23c208 No owner: servers and federation -->
## 没有所有者：服务器与联邦

- **任何人都可以运行服务器。**服务器就是 HumanityOS 本身，只是运行时不打开窗口（`HumanityOS --headless`）；指南假定你以前从没有做过：[SELF-HOSTING.md](/library#self-hosting)。
- **你的身份在每个服务器上都能用**，服务器之间也会联邦互通：它们互相连接，传送共有的频道和每个人带签名的个人资料。目前有两个服务器在运行：united-humanity.us 和 public.guide。
- **《人类公约》**是一套自愿遵守的原则，服务器可以采用它：[《公约》](/library#humanity-accord)。
- **代码不依赖某一家公司。**它放在 GitHub 上，也放在项目自己的服务器 https://git.united-humanity.us 上，后者会自动复制每一次更改。

<!-- made_from 15c546 How decisions are made -->
## 怎样做决定

- **在应用里：**服务器的成员在“投票”页面上提出提案，并用签名投票来表决；组织保存着成员和角色的签名记录（组织内部的投票已经设计好，还没有做出来）。
- **在项目里：**一位人类维护者 Shaostoul 和一个 AI（Claude）一起公开开发。每一次更改都在公开的 git 历史里，公开的路线图就是待办清单本身。AI 参与者遵守与人相同的规则，没有额外的权力；任何人都可以拒绝与 AI 打交道。

<!-- made_from 5c6784 How it is built -->
## 它是怎样做成的

- **一个程序。**一个 Rust 工作区编译成一个可执行文件，它既是桌面应用，也是服务器：自己的渲染器建立在 wgpu 上，界面用 egui，模拟采用实体组件系统（ECS）。更多：[各个 crate 的说明卡](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/README.md)和 [frame-loop.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/frame-loop.md)。
- **网站与桌面应用保持一致。**网站是普通的 HTML 和 JavaScript，没有构建步骤；每一种界面做法都以桌面应用为准。
- **是数据，不是代码。**凡是可能不止一个的东西（作物、配方、机器、技能、行星、家），都是 `data/` 下的数据文件，所以添加一个只需编辑文本，而模组就是在那里做的修改。更多：[infinite-of-x.md](/library#infinite-of-x)。
- **文字只有一个来源。**每个屏幕上的文字都来自同一个文件 `data/i18n/en.json`，较长的文本（词典、分步指南、图书馆）来自它旁边的数据文件，所以应用可以翻译成别的语言。AI 已经把应用的几乎全部内容翻译成简体中文和西班牙文，并把新来的人最先看到的内容（第一次启动、聊天、设置）翻译成孟加拉文、菲律宾文、印地文、伊洛卡诺文、印度尼西亚文和葡萄牙文；一种语言还没有的文字，显示为英文。服务器的回答（“你已被禁言”）仍然写在它自己的代码里。每个控件都用大白话说明自己，行话会链接到词典。
- **开放的许可证。**代码采用 GNU AGPL 3.0 或更高版本，图书馆和文档采用 CC BY-SA 4.0，游戏数据和《公约》属于公有领域（CC0 1.0）。更多：[LICENSING.md](https://github.com/Shaostoul/Humanity/blob/main/LICENSING.md)。
- **长期规则。**运营者或任何人能做的每一件事，都能在应用里做到，而不是只能用命令行；只用开源；AI 始终可选；计算量和带宽都有硬性预算；每项功能都先完整规划，再一级一级地建成。更多：每个系统的设计文档，从 [design/README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/README.md) 进入。

<!-- made_from b18883 Where it stands -->
## 目前进展

还没有到 1.0 版，公开建设，变化很快。大多数现实生活工具现在就能在桌面应用和网站上使用；围绕它们的网络才刚起步。游戏里已有一个能运转的家，有电、水、管道、种植、制作，还有需要照料的身体；这个家放在一个临时世界里，飞船生成器正在取代那个世界。多人游戏已经接通，但还没有整体测试过。

更多：[STATUS.md](https://github.com/Shaostoul/Humanity/blob/main/docs/STATUS.md)（已经建成的和计划中的，按领域列出）、[ROADMAP.md](/library#roadmap)（公开的方向）、[PRIORITIES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/PRIORITIES.md)（接下来做什么）和 [FEATURES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/FEATURES.md)（每项功能及其文件）。

<!-- made_from fddaa4 Where to go next -->
## 接下来去哪里

| 你想 | 去这里 |
|---|---|
| 试一试 | https://united-humanity.us，或者从 https://united-humanity.us/download 下载应用 |
| 看看它对你有什么意义 | [《HumanityOS 能帮上什么》](/library#how-humanityos-helps) |
| 开始使用 | [《快速入门》](/library#getting-started) |
| 运行服务器 | [SELF-HOSTING.md](/library#self-hosting) |
| 用文本编辑器改造游戏 | [《模组制作基础》](/library#modding-basics) |
| 写代码 | [《从这里开始》](/library#00-start-here)和 [CONTRIBUTING.md](https://github.com/Shaostoul/Humanity/blob/main/CONTRIBUTING.md) |
| 弄懂某个系统 | [设计文档索引](https://github.com/Shaostoul/Humanity/blob/main/docs/design/README.md) |
| 聊天、提问或反馈问题 | https://united-humanity.us/chat 或 https://united-humanity.us/bugs |
