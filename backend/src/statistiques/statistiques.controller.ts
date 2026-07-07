import { Controller, Get, Post, Body, Patch, Param, Delete, UseGuards } from '@nestjs/common';
import { StatistiquesService } from './statistiques.service';
import { CreateStatistiqueDto } from './dto/create-statistique.dto';
import { UpdateStatistiqueDto } from './dto/update-statistique.dto';
import { JwtAuthGuard } from '../auth/jwt-auth.guard';

@Controller('statistiques')
export class StatistiquesController {
  constructor(private readonly statistiquesService: StatistiquesService) {}

  @UseGuards(JwtAuthGuard)
  @Post()
  create(@Body() createStatistiqueDto: CreateStatistiqueDto) {
    return this.statistiquesService.create(createStatistiqueDto);
  }

  @Get()
  findAll() {
    return this.statistiquesService.findAll();
  }

  @Get(':id')
  findOne(@Param('id') id: string) {
    return this.statistiquesService.findOne(+id);
  }

  @UseGuards(JwtAuthGuard)
  @Patch(':id')
  update(@Param('id') id: string, @Body() updateStatistiqueDto: UpdateStatistiqueDto) {
    return this.statistiquesService.update(+id, updateStatistiqueDto);
  }

  @UseGuards(JwtAuthGuard)
  @Delete(':id')
  remove(@Param('id') id: string) {
    return this.statistiquesService.remove(+id);
  }
}
